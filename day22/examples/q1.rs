//! Day 22 題 1 參考解答
//!
//! 執行：cargo run --example q1 -- prices:import --file ../data/practice-1.csv --date 2026-12-15，
//! 再 cargo run --example q1 -- orders:check --date 2026-12-15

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
    // 交易日是這天或更早、還在等待中的委託。
    let orders = Order::query()
        .filter(Order::pending() & Order::trade_date.le(date))
        .with(Order::stock)
        .order_by(Order::id)
        .get()
        .await?;

    for order in &orders {
        let day = DailyPrice::first_where(DailyPrice::stock_id.eq(order.stock_id) & DailyPrice::date.eq(date)).await?;

        let result = match &day {
            None => "那天沒有股價".to_string(),
            Some(day) => match order.fill_price(day) {
                Some(price) => format!("會成交，成交價 {price}"),
                None => format!("不會成交（開 {} 高 {} 低 {}）", day.open, day.high, day.low),
            },
        };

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
