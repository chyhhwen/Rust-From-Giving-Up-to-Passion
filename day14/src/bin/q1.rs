//! Day 14 題 1：匯入股價檔
//!
//! 執行你的練習：cargo run --bin q1 -- prices:import ../data/practice-1.csv
//! 參考解答：examples/q1.rs（cargo run --example q1 -- prices:import ../data/practice-1.csv）
//!
//! 讀檔和挑出我們交易的股票已經寫好了（第 7 天做過），你要把它們存進資料庫：
//!   1. 股票：用 row!(Stock { code: ..., name: ..., kind: ... }) 做出每一列，
//!      Stock::upsert(列, [Stock::code], (Stock::name, Stock::kind)).await?
//!      意思是「代號一樣的就改名字和種類，沒有的新增」。
//!   2. 用 Stock::all().await? 做出「代號 → id」的 HashMap。
//!   3. 股價：收盤價是空字串的（沒有成交）跳過，其他的用 row!(DailyPrice { stock_id: ..., date: date, ... })，
//!      再 DailyPrice::upsert(列, (DailyPrice::stock_id, DailyPrice::date), (要更新的欄位...)).await?
//!   4. console.success 印出「已匯入 2026-12-01 的股價：8 支股票、8 筆股價」。
//! 提示：價格用 text.parse::<Decimal>()；漲跌讀不懂就當 0：.unwrap_or_default()。
//!       同一個檔案匯入兩次也不會出錯，這就是 upsert 的好處。

#![allow(unused_variables, unused_imports)]

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use app::actions::prices::{Quote, parse_date};
use app::models::{DailyPrice, Stock, StockKind};
use laravel::console::{Console, command};
use laravel::model::row;
use laravel::numeric::Decimal;
use laravel::prelude::*;

/// 匯入一個股價檔
#[command("prices:import")]
async fn import_prices(
    /// 股價檔，例如 ../data/practice-1.csv
    file: PathBuf,
    console: &mut Console,
) -> laravel::Result<()> {
    let csv = tokio::fs::read_to_string(&file)
        .await
        .with_context(|| format!("讀不到 {}", file.display()))?;

    let mut quotes = Vec::new();

    for quote in csv::Reader::from_reader(csv.as_bytes()).deserialize::<Quote>() {
        let quote = quote.context("股價檔的格式不對")?;

        if let Some(kind) = StockKind::from_code(&quote.code) {
            quotes.push((quote, kind));
        }
    }

    let Some((first, _)) = quotes.first() else {
        return Err(laravel::Error::msg("股價檔裡沒有股票"));
    };

    let date = parse_date(&first.date)?;

    todo!("題 1：把 quotes 存進 stocks 和 daily_prices")
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
