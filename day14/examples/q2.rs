//! Day 14 題 2 參考解答
//!
//! 執行：cargo run --example q2 -- prices:movers 2026-12-02

use std::process::ExitCode;

use app::models::DailyPrice;
use laravel::console::{Console, command};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

/// 漲跌幅，單位是 %，取到小數第二位。前一天的收盤價是「收盤價 − 漲跌」。
fn percent(price: &DailyPrice) -> Decimal {
    let previous = &price.close - &price.change;

    (&price.change * Decimal::from(100) / previous).round(2)
}

/// 列出某天漲最多、跌最多的股票，還有鎖漲停、鎖跌停的
#[command("prices:movers")]
async fn movers(
    /// 日期，例如 2026-12-02
    date: Date,
    console: &mut Console,
) -> laravel::Result<()> {
    let mut prices = DailyPrice::query()
        .filter(DailyPrice::date.eq(date))
        .with(DailyPrice::stock)
        .get()
        .await?;

    if prices.is_empty() {
        console.error(format!("{date} 沒有股價，先用 prices:import 匯入"));
        return Ok(());
    }

    prices.sort_by_key(|price| std::cmp::Reverse(percent(price)));

    let line = |price: &DailyPrice| {
        format!("  {} {} 收 {}（{}%）", price.stock.code, price.stock.name, price.close, percent(price))
    };

    let zero = Decimal::from(0);

    console.line(format!("{date} 漲最多："));
    for price in prices.iter().filter(|price| price.change > zero).take(3) {
        console.line(line(price));
    }

    console.line(format!("{date} 跌最多："));
    for price in prices.iter().rev().filter(|price| price.change < zero).take(3) {
        console.line(line(price));
    }

    for price in &prices {
        if price.is_locked_up() {
            console.line(format!("鎖漲停：{} {}", price.stock.code, price.stock.name));
        }
        if price.is_locked_down() {
            console.line(format!("鎖跌停：{} {}", price.stock.code, price.stock.name));
        }
    }

    Ok(())
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
