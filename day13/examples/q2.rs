//! Day 13 題 2 參考解答
//!
//! 執行：cargo run --example q2 -- prices:add 2302 2026-12-01 150.5
//!       cargo run --example q2 -- stocks:show 2302

use std::process::ExitCode;

use app::models::{DailyPrice, Stock, StockKind};
use laravel::console::{Console, command};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

/// 用代號找股票，找不到就是錯誤。
async fn find_stock(code: &str) -> laravel::Result<Stock> {
    let stock = Stock::query().filter(Stock::code.eq(code)).first().await?;

    stock.ok_or_else(|| laravel::Error::msg(format!("找不到代號 {code}，先用 stocks:add 新增")))
}

/// 記下一支股票某天的收盤價（練習用：開高低都當成收盤價）
#[command("prices:add")]
async fn add_price(
    /// 代號
    code: String,
    /// 日期，例如 2026-12-01
    date: Date,
    /// 收盤價
    close: Decimal,
    console: &mut Console,
) -> laravel::Result<()> {
    let stock = find_stock(&code).await?;

    let previous = stock
        .prices()
        .filter(DailyPrice::date.lt(date))
        .order_by(DailyPrice::date.desc())
        .first()
        .await?;

    let change = match &previous {
        Some(previous) => &close - &previous.close,
        None => Decimal::from(0),
    };

    let price = create!(DailyPrice {
        stock: &stock,
        date: date,
        open: close.clone(),
        high: close.clone(),
        low: close.clone(),
        close: close,
        change: change,
        volume: 0,
    })
    .await?;

    console.success(format!("{} {} 收 {}（{}）", stock.code, price.date, price.close, price.change));

    Ok(())
}

/// 顯示一支股票和它最近五天的價格
#[command("stocks:show")]
async fn show_stock(
    /// 代號
    code: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let stock = find_stock(&code).await?;
    let prices = stock.prices().order_by(DailyPrice::date.desc()).limit(5).get().await?;

    let kind = match stock.kind {
        StockKind::Common => "普通股",
        StockKind::Etf => "ETF",
    };

    console.line(format!("{} {}（{kind}）", stock.code, stock.name));

    if prices.is_empty() {
        console.info("還沒有股價");
    }

    for price in &prices {
        console.line(format!("  {} 收 {}（{}）", price.date, price.close, price.change));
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
