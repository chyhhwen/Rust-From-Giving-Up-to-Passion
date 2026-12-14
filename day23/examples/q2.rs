//! Day 23 題 2 參考解答
//!
//! 執行：cargo run --example q2 -- prices:import --file ../data/practice-2.csv --date 2026-12-16

use std::path::PathBuf;
use std::process::ExitCode;

use app::actions::prices;
use app::market::format_twd;
use app::models::{DailyPrice, Holding, Order, OrderStatus, Side, Stock, User};
use laravel::console::{Console, command};
use laravel::prelude::*;
use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

/// 匯入一個股價檔，並撮合等這天股價的委託
#[command("prices:import")]
async fn import_prices(
    /// 股價檔，例如 ../data/practice-2.csv
    #[arg(long)]
    file: PathBuf,
    /// 練習用：把股價當成這一天的（例如 2026-12-16）
    #[arg(long)]
    date: Option<Date>,
    console: &mut Console,
) -> laravel::Result<()> {
    let csv = tokio::fs::read_to_string(&file)
        .await
        .with_context(|| format!("讀不到 {}", file.display()))?;

    let date = prices::import(&csv, date).await?;
    console.success(format!("已匯入 {date} 的股價"));

    // 股價進來了，馬上撮合，不用再記得跑另一個指令。
    settle(date, console).await
}

/// 用某一天的股價撮合等待中的委託
#[command("orders:settle")]
async fn settle_orders(
    /// 用哪一天的股價，例如 2026-12-16
    #[arg(long)]
    date: Date,
    console: &mut Console,
) -> laravel::Result<()> {
    settle(date, console).await
}

async fn settle(date: Date, console: &mut Console) -> laravel::Result<()> {
    let orders = Order::query()
        .filter(Order::pending() & Order::trade_date.le(date))
        .order_by(Order::id)
        .get()
        .await?;

    for order in &orders {
        let result = settle_one(order, date).await?;

        console.line(format!("委託 #{}：{result}", order.id));
    }

    console.success(format!("用 {date} 的股價處理了 {} 筆委託", orders.len()));

    Ok(())
}

async fn settle_one(order: &Order, date: Date) -> laravel::Result<String> {
    db::transaction(async |_| {
        let user = User::lock(order.user_id).await?;

        let order = Order::query()
            .filter(Order::id.eq(order.id) & Order::pending())
            .first()
            .await?;

        let Some(order) = order else {
            return Ok("已經不是等待中，跳過".to_string());
        };

        let day = DailyPrice::first_where(DailyPrice::stock_id.eq(order.stock_id) & DailyPrice::date.eq(date)).await?;

        match day.and_then(|day| order.fill_price(&day)) {
            Some(price) => fill(user, order, price, date).await,
            // 委託當日有效：沒成交就失效。股價檔裡沒有這支股票（那天沒交易）也一樣。
            None => close(user, order, OrderStatus::Expired, date).await,
        }
    })
    .await
}

/// 用 `price` 成交，更新持股和現金，回傳一行說明。要在拿著使用者鎖的 transaction 裡呼叫。
async fn fill(mut user: User, mut order: Order, price: Decimal, date: Date) -> laravel::Result<String> {
    let stock = Stock::find_or_fail(order.stock_id).await?;
    let charges = stock.charges(order.side, &price, order.quantity);
    let held = Holding::user_id.eq(user.id) & Holding::stock_id.eq(stock.id);

    let result = match order.side {
        Side::Buy => {
            let mut holding = Holding::first_or_create(
                held,
                create!(Holding {
                    quantity: 0,
                    cost: 0,
                    ..
                }),
            )
            .await?;

            update!(holding { quantity += order.quantity, cost += charges.cost() }).await?;
            user.add_cash(order.reserved - charges.cost()).await?;

            format!(
                "{} 用 {price} 買進 {} 股，花了 {} 元",
                stock.code,
                format_twd(order.quantity),
                format_twd(charges.cost())
            )
        }
        Side::Sell => {
            // 下單時檢查過可以賣的股數，所以一定有這筆持股。
            let mut holding = Holding::query().filter(held).first_or_fail().await?;

            if holding.quantity == order.quantity {
                // 全部賣掉：整列刪掉，不留一筆 0 股的持股。
                holding.delete().await?;
            } else {
                // 賣掉一部分：成本照股數比例扣掉。
                let cost = holding.cost * order.quantity / holding.quantity;

                update!(holding { quantity -= order.quantity, cost -= cost }).await?;
            }

            user.add_cash(charges.proceeds()).await?;

            format!(
                "{} 用 {price} 賣出 {} 股，手續費 {}、證交稅 {}，拿回 {} 元",
                stock.code,
                format_twd(order.quantity),
                format_twd(charges.fee),
                format_twd(charges.tax),
                format_twd(charges.proceeds())
            )
        }
    };

    update!(order {
        status: OrderStatus::Filled,
        reserved: 0,
        filled_price: price,
        amount: charges.amount,
        fee: charges.fee,
        tax: charges.tax,
        settled_on: date,
    })
    .await?;

    Ok(result)
}

/// 結束沒成交的委託，退回保留的現金。賣出委託沒有保留現金，reserved 是 0。
async fn close(mut user: User, mut order: Order, status: OrderStatus, date: Date) -> laravel::Result<String> {
    user.add_cash(order.reserved).await?;

    let refund = order.reserved;

    update!(order {
        status,
        reserved: 0,
        settled_on: date,
    })
    .await?;

    Ok(if refund > 0 {
        format!("沒有成交，失效，退回 {} 元", format_twd(refund))
    } else {
        "沒有成交，失效".to_string()
    })
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
