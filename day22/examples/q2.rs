//! Day 22 題 2 參考解答
//!
//! 執行：cargo run --example q2 -- orders:settle --date 2026-12-15
//! （股價要先用題 1 的 prices:import --date 2026-12-15 匯入過）

use std::process::ExitCode;

use app::market::format_twd;
use app::models::{DailyPrice, Holding, Order, OrderStatus, Side, Stock, User};
use laravel::console::{Console, command};
use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::Date;

/// 用 `date` 的股價撮合等這天（或更早）的買進委託
#[command("orders:settle")]
async fn settle(
    /// 用哪一天的股價，例如 2026-12-15
    #[arg(long)]
    date: Date,
    console: &mut Console,
) -> laravel::Result<()> {
    let orders = Order::query()
        .filter(Order::pending() & Order::side.eq(Side::Buy) & Order::trade_date.le(date))
        .order_by(Order::id)
        .get()
        .await?;

    for order in &orders {
        let result = settle_one(order, date).await?;

        console.line(format!("委託 #{}：{result}", order.id));
    }

    console.success(format!("處理了 {} 筆買進委託", orders.len()));

    Ok(())
}

/// 撮合一筆買進委託，回傳結果的說明。
async fn settle_one(order: &Order, date: Date) -> laravel::Result<String> {
    db::transaction(async |_| {
        let mut user = User::lock(order.user_id).await?;

        // 拿到鎖以後再讀一次：等鎖的時候，這筆委託可能已經被取消了。
        let order = Order::query()
            .filter(Order::id.eq(order.id) & Order::pending())
            .first()
            .await?;

        let Some(mut order) = order else {
            return Ok("已經不是等待中，跳過".to_string());
        };

        let day = DailyPrice::first_where(DailyPrice::stock_id.eq(order.stock_id) & DailyPrice::date.eq(date)).await?;

        let Some(price) = day.and_then(|day| order.fill_price(&day)) else {
            return Ok("沒有成交，還在等待中".to_string());
        };

        let stock = Stock::find_or_fail(order.stock_id).await?;
        let charges = stock.charges(Side::Buy, &price, order.quantity);

        // 第一次買這支股票時先建一筆 0 股的持股，再加上去。
        let mut holding = Holding::first_or_create(
            Holding::user_id.eq(user.id) & Holding::stock_id.eq(stock.id),
            create!(Holding {
                quantity: 0,
                cost: 0,
                ..
            }),
        )
        .await?;

        update!(holding { quantity += order.quantity, cost += charges.cost() }).await?;

        // 下單時用限價保留的錢，減掉實際花的，多的退回現金。
        let refund = order.reserved - charges.cost();
        user.add_cash(refund).await?;

        update!(order {
            status: OrderStatus::Filled,
            reserved: 0,
            filled_price: price.clone(),
            amount: charges.amount,
            fee: charges.fee,
            tax: charges.tax,
            settled_on: date,
        })
        .await?;

        Ok(format!(
            "{} 用 {price} 買進 {} 股，花了 {} 元，退回 {} 元",
            stock.code,
            format_twd(order.quantity),
            format_twd(charges.cost()),
            format_twd(refund)
        ))
    })
    .await
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
