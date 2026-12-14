//! 股價檔：證交所「上市個股日成交資訊」的格式、下載，和把它存進資料庫。

use std::collections::HashMap;

use laravel::cache;
use laravel::http::client;
use laravel::model::row;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::{Date, Time, time};
use serde::Deserialize;

use crate::market;
use crate::models::{DailyPrice, Stock, StockKind};

/// 證交所的上市個股日成交資訊，只有最近一個交易日。
pub const SOURCE: &str = "https://www.twse.com.tw/exchangeReport/STOCK_DAY_ALL?response=open_data";

/// 這個時間以後，證交所通常已經公布當天的檔案。
const PUBLISHED_AT: Time = time(16, 0, 0, 0);

/// CSV 的一列。數字先當文字讀，因為 csv 會把數字讀成浮點數，存不準價格。
#[derive(Deserialize)]
pub struct Quote {
    #[serde(rename = "日期")]
    pub date: String,
    #[serde(rename = "證券代號")]
    pub code: String,
    #[serde(rename = "證券名稱")]
    pub name: String,
    #[serde(rename = "成交股數")]
    pub volume: String,
    #[serde(rename = "開盤價")]
    pub open: String,
    #[serde(rename = "最高價")]
    pub high: String,
    #[serde(rename = "最低價")]
    pub low: String,
    #[serde(rename = "收盤價")]
    pub close: String,
    #[serde(rename = "漲跌價差")]
    pub change: String,
}

/// 從證交所下載最新的收盤資料。（第 26 天）
pub async fn download() -> laravel::Result<String> {
    let response = client::get(SOURCE)
        .timeout(30.seconds())
        .retry(3, 1.seconds())
        .ensure_successful()
        .await?;

    Ok(response.text().into_owned())
}

/// 存下 `csv` 裡的股票和股價，回傳是哪一天的股價。（第 14 天的題 1）
/// `date` 有值時改用這天，練習時用來把舊檔案當成新的一天（第 22 天）。
pub async fn import(csv: &str, date: Option<Date>) -> laravel::Result<Date> {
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

    let date = match date {
        Some(date) => date,
        None => parse_date(&first.date)?,
    };

    let stocks = quotes.iter().map(|(quote, kind)| {
        row!(Stock {
            code: &quote.code,
            name: &quote.name,
            kind: *kind
        })
    });

    Stock::upsert(stocks, [Stock::code], (Stock::name, Stock::kind)).await?;

    let ids: HashMap<String, i64> = Stock::all()
        .await?
        .into_iter()
        .map(|stock| (stock.code, stock.id))
        .collect();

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
            // 漲跌只拿來顯示和判斷鎖漲跌停，讀不懂就當 0，不要因為一檔股票擋住所有人的委託。
            change: quote.change.parse::<Decimal>().unwrap_or_default(),
            volume: quote.volume.parse::<i64>()?,
        }));
    }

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

    Ok(date)
}

/// 資料庫裡最新有股價的那天。
pub async fn latest_date() -> laravel::Result<Option<Date>> {
    DailyPrice::query()
        .order_by(DailyPrice::date.desc())
        .value(DailyPrice::date)
        .await
}

/// 要不要匯入：資料庫裡最新的股價比應該已經公布的那天舊，而且一小時內沒試過。（第 25 天）
pub async fn are_due() -> laravel::Result<bool> {
    let expected = market::last_weekday_by(PUBLISHED_AT)?;
    let stored = latest_date().await?;

    Ok(stored.is_none_or(|date| date < expected) && cache::add("prices:import-tried", true, 1.hour()).await?)
}

/// 讀民國年的日期，例如 `1151202` 是 2026-12-02。
pub fn parse_date(text: &str) -> laravel::Result<Date> {
    let number: i32 = text.parse().with_context(|| format!("{text:?} 不是日期"))?;

    Ok(Date::new(
        i16::try_from(number / 10_000 + 1911)?,
        i8::try_from(number / 100 % 100)?,
        i8::try_from(number % 100)?,
    )?)
}
