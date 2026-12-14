//! Day 6 題 1：民國年的日期
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 證交所的檔案用民國年寫日期：1151202 是民國 115 年 12 月 2 日，也就是 2026-12-02。
//! 1. parse_minguo：把這種文字讀成 Date，讀不懂（不是數字、沒有這一天）就回傳 None。
//!    前後可能有空白，先 trim。
//! 2. to_minguo：反過來，把 Date 寫成 7 位數的文字。月和日不足兩位要補 0。
//! 提示：
//!   1151202 / 10_000 = 115，/ 100 % 100 = 12，% 100 = 2。
//!   Date::new(年: i16, 月: i8, 日: i8) 回傳 Result，2 月 30 日會是 Err。
//!   i32 轉 i16 用 i16::try_from(數字)，它也回傳 Result。
//!   在回傳 Option 的函式裡，Result 可以用 .ok()? 把錯誤變成 None 直接回傳。
//!   format!("{:02}", 2) 會寫出 "02"。

#![allow(unused_variables, dead_code)]

use laravel::time::civil::Date;

/// 讀民國年的日期，例如 `1151202` 是 2026-12-02。讀不懂就回傳 `None`。
fn parse_minguo(text: &str) -> Option<Date> {
    todo!("題 1：讀民國年")
}

/// 把日期寫回民國年，例如 2026-12-02 是 `1151202`。
fn to_minguo(date: Date) -> String {
    todo!("題 1：寫回民國年")
}

fn main() {
    for text in ["1151202", " 1151207 ", "1000101", "1150230", "115/12/02", ""] {
        match parse_minguo(text) {
            Some(date) => println!("{text:>11} → {date}（{:?}），寫回去是 {}", date.weekday(), to_minguo(date)),
            None => println!("{text:>11} → 讀不懂"),
        }
    }
}
