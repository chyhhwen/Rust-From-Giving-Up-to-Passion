//! Day 3 題 2：要漲多少才不會賠？
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 1. 替 Charges 加兩個方法：
//!      cost()     買進要付的錢 = 成交金額 + 手續費
//!      proceeds() 賣出拿到的錢 = 成交金額 - 手續費 - 證交稅
//! 2. 寫 fn break_even(price: &Decimal, quantity: i64) -> Decimal：
//!      用 price 買進 quantity 股之後，最低要用多少錢賣出，拿回來的錢才「大於」買進付出的錢。
//!      從 price 開始，每次加一個升降單位（tick 已經寫好），直到 proceeds > cost 為止。
//! 提示：loop 裡每次 sell = &sell + tick(&sell)。

#![allow(unused_variables, dead_code)]

use laravel::numeric::Decimal;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Side {
    Buy,
    Sell,
}

#[derive(Debug, PartialEq)]
struct Charges {
    amount: i64,
    fee: i64,
    tax: i64,
}

impl Charges {
    fn new(side: Side, price: &Decimal, quantity: i64) -> Self {
        let amount = value(price, quantity);
        let minimum_fee = if quantity < 1_000 { 1 } else { 20 };

        Self {
            amount,
            fee: (amount * 1_425 / 1_000_000).max(minimum_fee),
            tax: match side {
                Side::Buy => 0,
                Side::Sell => amount * 3 / 1_000,
            },
        }
    }

    // 在這裡加上 cost() 和 proceeds()
}

fn value(price: &Decimal, quantity: i64) -> i64 {
    (price * Decimal::from(quantity)).to_i64().expect("金額放得進 i64")
}

fn tick(price: &Decimal) -> Decimal {
    let cents = match price.to_i64().unwrap_or(i64::MAX) {
        ..10 => 1,
        ..50 => 5,
        ..100 => 10,
        ..500 => 50,
        ..1_000 => 100,
        _ => 500,
    };

    Decimal::from(cents) / Decimal::from(100)
}

fn break_even(price: &Decimal, quantity: i64) -> Decimal {
    todo!("題 2：找出不會賠錢的最低賣價")
}

fn main() {
    for (price, quantity) in [("100", 1_000), ("152.5", 1_000), ("9.5", 1_000), ("48.3", 1), ("980", 2_000)] {
        let price: Decimal = price.parse().unwrap();
        let sell = break_even(&price, quantity);
        let rise = (&sell - &price) / &price * Decimal::from(100);
        println!("{price} 元買 {quantity} 股 → 至少要賣 {sell} 元（漲 {}%）", rise.round(2));
    }
}
