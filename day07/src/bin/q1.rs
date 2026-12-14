//! Day 7 題 1：讀證交所的收盤資料
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 寫 read(csv)，回傳檔案的日期和我們交易的每支股票：
//!   1. 用 csv::Reader::from_reader(csv.as_bytes()).deserialize::<Quote>() 一列一列讀。
//!      每一列是 Result，格式不對就用 ? 回傳錯誤（可以加 .context("...") 說明）。
//!   2. 日期用第一列的「日期」欄，交給 parse_date。
//!   3. StockKind::from_code 回傳 None 的代號跳過（let ... else { continue; }）。
//!   4. 收盤價是空字串代表今天沒有成交，price 是 None；
//!      否則把開高低收、漲跌讀成 Decimal，成交股數讀成 i64，放進 Some(DailyPrice { ... })。
//!   5. 一列都沒有的話回傳錯誤：Err(laravel::Error::msg("..."))。
//! 提示：text.parse::<Decimal>() 回傳 Result，後面可以接 .with_context(|| format!(...))?。
//!       .context 和 .with_context 來自 laravel::ErrorContext，上面已經 use 了。

#![allow(unused_variables, dead_code, unused_imports)]

use laravel::ErrorContext;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use serde::Deserialize;

/// 證交所 CSV 的一列。數字先當文字讀，因為 csv 會把數字讀成浮點數，存不準價格。
#[derive(Deserialize)]
struct Quote {
    #[serde(rename = "日期")]
    date: String,
    #[serde(rename = "證券代號")]
    code: String,
    #[serde(rename = "證券名稱")]
    name: String,
    #[serde(rename = "成交股數")]
    volume: String,
    #[serde(rename = "開盤價")]
    open: String,
    #[serde(rename = "最高價")]
    high: String,
    #[serde(rename = "最低價")]
    low: String,
    #[serde(rename = "收盤價")]
    close: String,
    #[serde(rename = "漲跌價差")]
    change: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum StockKind {
    Common,
    Etf,
}

impl StockKind {
    /// 第 4 天的答案。不交易的代號回傳 `None`。
    fn from_code(code: &str) -> Option<Self> {
        let digits = code.trim_end_matches(['A', 'L', 'R', 'T', 'U']);

        if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }

        if digits.starts_with("00") {
            return Some(Self::Etf);
        }

        let is_common = code.len() == 4 && code == digits && !code.starts_with('0') && !code.starts_with("91");

        is_common.then_some(Self::Common)
    }
}

/// 一支股票一天的價格（第 5 天）。
#[derive(Debug)]
struct DailyPrice {
    open: Decimal,
    high: Decimal,
    low: Decimal,
    close: Decimal,
    change: Decimal,
    volume: i64,
}

/// 我們交易的一支股票，和它這天的價格。沒有成交的話 `price` 是 `None`。
struct Row {
    code: String,
    name: String,
    kind: StockKind,
    price: Option<DailyPrice>,
}

/// 第 6 天的答案，改成回傳 `laravel::Result`，讀不懂時說是哪段文字。
fn parse_date(text: &str) -> laravel::Result<Date> {
    let number: i32 = text.parse().with_context(|| format!("{text:?} 不是日期"))?;

    Ok(Date::new(
        i16::try_from(number / 10_000 + 1911)?,
        i8::try_from(number / 100 % 100)?,
        i8::try_from(number % 100)?,
    )?)
}

/// `data` 資料夾裡的練習檔，例如 `practice-1.csv`。
fn practice_file(name: &str) -> laravel::Result<String> {
    let path = format!("{}/../data/{name}", env!("CARGO_MANIFEST_DIR"));

    std::fs::read_to_string(&path).with_context(|| format!("讀不到 {path}"))
}

/// 讀一份 CSV，回傳日期和我們交易的股票（不交易的代號跳過）。
fn read(csv: &str) -> laravel::Result<(Date, Vec<Row>)> {
    todo!("題 1：讀證交所的 CSV")
}

fn main() -> laravel::Result<()> {
    let (date, rows) = read(&practice_file("practice-3.csv")?)?;

    println!("{date} 共 {} 支我們交易的股票", rows.len());

    for row in &rows {
        match &row.price {
            Some(price) => println!(
                "{} {}（{:?}）：收 {}（{}），成交 {} 股",
                row.code, row.name, row.kind, price.close, price.change, price.volume
            ),
            None => println!("{} {}（{:?}）：今天沒有成交", row.code, row.name, row.kind),
        }
    }

    Ok(())
}
