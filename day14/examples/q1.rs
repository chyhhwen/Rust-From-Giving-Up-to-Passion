//! Day 14 題 1 參考解答
//!
//! 執行：cargo run --example q1 -- prices:import ../data/practice-1.csv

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

    // 1. 讀每一列，只留下我們交易的股票。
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

    // 2. 股票：代號一樣的改名字和種類，沒有的新增。
    let stocks = quotes.iter().map(|(quote, kind)| {
        row!(Stock {
            code: &quote.code,
            name: &quote.name,
            kind: *kind
        })
    });

    Stock::upsert(stocks, [Stock::code], (Stock::name, Stock::kind)).await?;

    // 3. 代號 → id，股價要用 id 連到股票。
    let ids: HashMap<String, i64> = Stock::all()
        .await?
        .into_iter()
        .map(|stock| (stock.code, stock.id))
        .collect();

    // 4. 股價：同一支股票同一天的改數字，沒有的新增。沒有成交的（收盤價空白）跳過。
    let mut prices = Vec::new();

    for (quote, _) in quotes.iter().filter(|(quote, _)| !quote.close.is_empty()) {
        let price = |text: &str| {
            text.parse::<Decimal>()
                .with_context(|| format!("{} 的價格不對", quote.code))
        };

        prices.push(row!(DailyPrice {
            stock_id: ids[&quote.code],
            date: date,
            open: price(&quote.open)?,
            high: price(&quote.high)?,
            low: price(&quote.low)?,
            close: price(&quote.close)?,
            change: quote.change.parse::<Decimal>().unwrap_or_default(),
            volume: quote.volume.parse::<i64>()?,
        }));
    }

    let count = prices.len();

    DailyPrice::upsert(
        prices,
        (DailyPrice::stock_id, DailyPrice::date),
        (
            DailyPrice::open,
            DailyPrice::high,
            DailyPrice::low,
            DailyPrice::close,
            DailyPrice::change,
            DailyPrice::volume,
        ),
    )
    .await?;

    console.success(format!("已匯入 {date} 的股價：{} 支股票、{count} 筆股價", quotes.len()));

    Ok(())
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
