//! Day 6 題 1 參考解答
//!
//! 執行：cargo run --example q1

use laravel::time::civil::Date;

/// 讀民國年的日期，例如 `1151202` 是 2026-12-02。讀不懂就回傳 `None`。
fn parse_minguo(text: &str) -> Option<Date> {
    let number: i32 = text.trim().parse().ok()?;

    let year = i16::try_from(number / 10_000 + 1911).ok()?;
    let month = i8::try_from(number / 100 % 100).ok()?;
    let day = i8::try_from(number % 100).ok()?;

    Date::new(year, month, day).ok()
}

/// 把日期寫回民國年，例如 2026-12-02 是 `1151202`。
fn to_minguo(date: Date) -> String {
    format!("{}{:02}{:02}", date.year() - 1911, date.month(), date.day())
}

fn main() {
    for text in ["1151202", " 1151207 ", "1000101", "1150230", "115/12/02", ""] {
        match parse_minguo(text) {
            Some(date) => println!("{text:>11} → {date}（{:?}），寫回去是 {}", date.weekday(), to_minguo(date)),
            None => println!("{text:>11} → 讀不懂"),
        }
    }
}
