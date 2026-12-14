//! Day 2 題 1：升降單位
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 寫 fn tick(price: &Decimal) -> Decimal，回傳普通股在 price 這個價位的升降單位：
//!   未滿 10 元 0.01、未滿 50 元 0.05、未滿 100 元 0.1、未滿 500 元 0.5、未滿 1000 元 1、1000 元以上 5
//! 提示：price.to_i64() 會把小數捨去（49.95 → 49），回傳 Option<i64>。
//!       先決定「幾分錢」，最後再用 Decimal::from(分) / Decimal::from(100) 換成元。
//!       match 可以用範圍：..10 表示「小於 10」。

#![allow(unused_variables, dead_code)]

use laravel::numeric::Decimal;

fn tick(price: &Decimal) -> Decimal {
    todo!("題 1：回傳升降單位")
}

fn main() {
    for text in ["9.99", "10", "49.95", "50", "152.5", "499.5", "500", "980", "1000", "2215"] {
        let price: Decimal = text.parse().unwrap();
        println!("{text:>7} 元 → 每次跳 {} 元", tick(&price));
    }
}
