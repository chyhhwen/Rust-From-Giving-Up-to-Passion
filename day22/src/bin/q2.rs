//! Day 22 題 2：撮合買進委託
//!
//! 執行你的練習：cargo run --bin q2 -- orders:settle --date 2026-12-15
//! （股價要先用題 1 的 prices:import --date 2026-12-15 匯入過）
//! 參考解答：examples/q2.rs（cargo run --example q2 -- orders:settle --date 2026-12-15）
//!
//! 找委託、鎖使用者、重讀委託、找股價和成交價都寫好了。補上「成交」這一段：
//!   1. 用 stock.charges(Side::Buy, &price, order.quantity) 算出成交金額和手續費。
//!   2. 持股：Holding::first_or_create(這個人這支股票的條件, create!(Holding { quantity: 0, cost: 0, .. }))，
//!      再 update!(holding { quantity += …, cost += charges.cost() })。
//!   3. 退錢：下單時保留了 order.reserved，實際花了 charges.cost()，差額加回 user 的現金。
//!   4. 委託改成 Filled：reserved 0，filled_price、amount、fee、tax、settled_on 填上。
//!   5. 回傳一行說明，像「2301 用 984.00 買進 1,000 股，花了 985,402 元，退回 1,001 元」。
//! 提示：這些都在 db::transaction 裡，中間任何一步出錯，前面做的都會還原。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code, unused_mut)]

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

        // 題 2-1 到 2-5
        todo!()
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
