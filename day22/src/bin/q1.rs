//! Day 22 題 1：哪些委託會成交
//!
//! 執行你的練習：cargo run --bin q1 -- prices:import --file ../data/practice-1.csv --date 2026-12-15，
//! 再 cargo run --bin q1 -- orders:check --date 2026-12-15
//! 參考解答：examples/q1.rs（cargo run --example q1 -- orders:check --date 2026-12-15）
//!
//! 寫一個只看不改的指令，列出每筆等待中的委託用 date 這天的股價會不會成交：
//!   1. 查出 Order::pending()、而且交易日 <= date 的委託（Order::trade_date.le(date)），
//!      .with(Order::stock) 一起載入股票，照 id 排。
//!   2. 每一筆用 DailyPrice::first_where(股票 id 相同 & 日期是 date) 找那天的股價，可能找不到（None）。
//!   3. 找到的話呼叫 order.fill_price(&day)：Some(價格) 是會成交，None 是不會。
//!      印出「會成交，成交價 984.00」「不會成交（開 … 高 … 低 …）」或「那天沒有股價」。
//! 提示：fill_price 就是第 5 天寫的那一個，src/ 已經把它搬進 Order 了。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code, unused_mut)]

use std::process::ExitCode;

use app::market::format_twd;
use app::models::{DailyPrice, Order, Side};
use laravel::console::{Console, command};
use laravel::time::civil::Date;

/// 看看等待中的委託用 `date` 的股價會不會成交，不會改資料庫
#[command("orders:check")]
async fn check(
    /// 用哪一天的股價，例如 2026-12-15
    #[arg(long)]
    date: Date,
    console: &mut Console,
) -> laravel::Result<()> {
    // 題 1-1：交易日是這天或更早、還在等待中的委託
    let orders: Vec<Order> = todo!();

    for order in &orders {
        // 題 1-2、1-3：找那天的股價，判斷會不會成交
        let result = String::new();

        console.line(format!(
            "#{} {} {} 限價 {} × {} 股：{result}",
            order.id,
            order.stock.code,
            match order.side {
                Side::Buy => "買進",
                Side::Sell => "賣出",
            },
            order.price,
            format_twd(order.quantity)
        ));
    }

    console.success(format!("交易日到 {date} 為止、還在等待中的委託有 {} 筆", orders.len()));

    Ok(())
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
