//! 臺灣證券交易所的時間和錢。這個系統只有台股，時間一律用台北時間。

use laravel::numeric::Decimal;
use laravel::time::{Dates, Timestamp};
use laravel::time::civil::{Date, Time, time};

pub const TIMEZONE: &str = "Asia/Taipei";

/// 開盤時間。開盤前的委託算當天，之後的算下一個交易日。
pub const OPENS_AT: Time = time(9, 0, 0, 0);

/// 新帳號的虛擬現金。
pub const STARTING_CASH: i64 = 1_000_000;

/// 台北的今天。
pub fn today() -> laravel::Result<Date> {
    Ok(laravel::now().in_tz(TIMEZONE)?.date())
}

/// 台北時間已經過了 `time` 的最近一個平日，例如收盤資料應該已經公布的那天。（第 25 天）
pub fn last_weekday_by(time: Time) -> laravel::Result<Date> {
    let now = laravel::now().in_tz(TIMEZONE)?;
    let mut date = now.date();

    if now.time() < time {
        date = date.yesterday()?;
    }

    while date.is_weekend() {
        date = date.yesterday()?;
    }

    Ok(date)
}

/// `date` 這天開盤的那一刻。
pub fn opening(date: Date) -> laravel::Result<Timestamp> {
    Ok(date.to_datetime(OPENS_AT).in_tz(TIMEZONE)?.timestamp())
}

/// `quantity` 股、每股 `price` 元值多少錢，小數無條件捨去。
pub fn value(price: &Decimal, quantity: i64) -> i64 {
    (price * Decimal::from(quantity))
        .to_i64()
        .expect("一筆交易的金額放得進 i64")
}

/// 加上千分位：1234567 → 1,234,567。
pub fn format_twd(amount: i64) -> String {
    let digits = amount.unsigned_abs().to_string();
    let mut text = String::new();

    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            text.push(',');
        }
        text.push(digit);
    }

    if amount < 0 { format!("-{text}") } else { text }
}
