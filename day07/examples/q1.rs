//! Day 7 題 1 參考解答
//!
//! 執行：cargo run --example q1

#![allow(dead_code)] // open、high 這些欄位題 2 才用到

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
    let mut date = None;
    let mut rows = Vec::new();

    for quote in csv::Reader::from_reader(csv.as_bytes()).deserialize::<Quote>() {
        let quote = quote.context("股價檔的格式不對")?;

        if date.is_none() {
            date = Some(parse_date(&quote.date)?);
        }

        let Some(kind) = StockKind::from_code(&quote.code) else {
            continue;
        };

        let price = if quote.close.is_empty() {
            None
        } else {
            let parse = |text: &str| {
                text.parse::<Decimal>()
                    .with_context(|| format!("{} 的價格 {text:?} 不對", quote.code))
            };

            Some(DailyPrice {
                open: parse(&quote.open)?,
                high: parse(&quote.high)?,
                low: parse(&quote.low)?,
                close: parse(&quote.close)?,
                change: parse(&quote.change)?,
                volume: quote.volume.parse().context("成交股數不對")?,
            })
        };

        rows.push(Row { code: quote.code, name: quote.name, kind, price });
    }

    let Some(date) = date else {
        return Err(laravel::Error::msg("股價檔裡沒有任何一列"));
    };

    Ok((date, rows))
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
