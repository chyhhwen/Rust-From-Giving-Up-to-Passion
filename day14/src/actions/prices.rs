//! 股價檔：證交所「上市個股日成交資訊」的格式。

use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Deserialize;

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

/// 讀民國年的日期，例如 `1151202` 是 2026-12-02。
pub fn parse_date(text: &str) -> laravel::Result<Date> {
    let number: i32 = text.parse().with_context(|| format!("{text:?} 不是日期"))?;

    Ok(Date::new(
        i16::try_from(number / 10_000 + 1911)?,
        i8::try_from(number / 100 % 100)?,
        i8::try_from(number % 100)?,
    )?)
}
