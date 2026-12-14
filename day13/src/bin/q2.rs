//! Day 13 題 2：股價和關聯
//!
//! 執行你的練習：cargo run --bin q2 -- prices:add 2302 2026-12-01 150.5
//!               cargo run --bin q2 -- stocks:show 2302
//! 參考解答：examples/q2.rs（cargo run --example q2 -- stocks:show 2302）
//!
//! prices:add {code} {date} {close}：
//!   1. 用 find_stock 找到股票（已經寫好了）。
//!   2. 用 stock.prices() 找「這天以前最近的一天」：
//!      .filter(DailyPrice::date.lt(date)).order_by(DailyPrice::date.desc()).first().await?
//!   3. 漲跌 change = 收盤價 − 前一天收盤價，沒有前一天就是 0。
//!   4. create!(DailyPrice { stock: &stock, date: date, ... }) 新增，開高低都填收盤價，volume 填 0。
//!   5. console.success 印出「2302 2026-12-02 收 152.50（2.00）」。
//!
//! stocks:show {code}：
//!   1. 印出「2302 山海電子（普通股）」，ETF 就寫 ETF。
//!   2. 用 stock.prices() 拿最近五天（日期大的在前面），一天一行：「  2026-12-03 收 156.00（3.50）」。
//!   3. 一天都沒有的話 console.info 印出「還沒有股價」。
//! 提示：Decimal 不是 Copy，要用 &close - &previous.close 相減，填好幾個欄位要 close.clone()。

#![allow(unused_variables, unused_imports, dead_code)]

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
    todo!("題 2：新增一天的股價")
}

/// 顯示一支股票和它最近五天的價格
#[command("stocks:show")]
async fn show_stock(
    /// 代號
    code: String,
    console: &mut Console,
) -> laravel::Result<()> {
    todo!("題 2：顯示股票和最近的股價")
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
