//! Day 3 題 1：手續費與證交稅
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 寫 Charges::new(side, price, quantity)，算出一筆交易的：
//!   amount：成交金額 = 價格 × 股數，小數捨去（value 已經幫你寫好）
//!   fee：手續費 = 成交金額 × 0.1425%，小數捨去；整股（1,000 股以上）最低 20 元，零股最低 1 元
//!   tax：證交稅，賣出才有 = 成交金額 × 0.3%，小數捨去；買進是 0
//! 提示：0.1425% 就是 1425 / 1,000,000。整數「先乘再除」，跟第 1 天一樣。
//!       最低 20 元可以用 .max(20)。

#![allow(unused_variables, dead_code)]

use laravel::numeric::Decimal;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Side {
    Buy,
    Sell,
}

/// 一筆交易的成交金額、手續費和證交稅，單位都是元。
#[derive(Debug, PartialEq)]
struct Charges {
    amount: i64,
    fee: i64,
    tax: i64,
}

impl Charges {
    fn new(side: Side, price: &Decimal, quantity: i64) -> Self {
        todo!("題 1：算出成交金額、手續費和證交稅")
    }
}

/// quantity 股、每股 price 元值多少錢，小數無條件捨去。
fn value(price: &Decimal, quantity: i64) -> i64 {
    (price * Decimal::from(quantity)).to_i64().expect("金額放得進 i64")
}

fn main() {
    for (side, price, quantity) in [
        (Side::Buy, "152.5", 1_000),
        (Side::Sell, "152.5", 1_000),
        (Side::Buy, "10", 1_000),
        (Side::Buy, "980", 3),
        (Side::Sell, "15.25", 37),
        (Side::Buy, "2215", 10_000),
    ] {
        let price: Decimal = price.parse().unwrap();
        println!("{side:?} {quantity} 股 @ {price} → {:?}", Charges::new(side, &price, quantity));
    }
}
