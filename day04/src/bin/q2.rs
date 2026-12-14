//! Day 4 題 2：種類決定升降單位和稅率
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 替 StockKind 加兩個方法：
//!   tick(self, price: &Decimal) -> Decimal
//!     普通股：跟第 2 天一樣
//!     ETF：未滿 50 元 0.01，50 元以上 0.05
//!   tax_per_mille(self) -> i64
//!     賣出時的證交稅，單位是千分之一：普通股 3、ETF 1
//! 然後讓 Charges::new 多收一個 kind 參數，稅率改用 kind.tax_per_mille()。
//! 提示：match 可以同時比對兩個值：match (self, price.to_i64().unwrap_or(i64::MAX)) { (Self::Common, ..10) => 1, ... }

#![allow(unused_variables, dead_code)]

use laravel::numeric::Decimal;

#[derive(Clone, Copy, Debug, PartialEq)]
enum StockKind {
    Common,
    Etf,
}

impl StockKind {
    fn tick(self, price: &Decimal) -> Decimal {
        todo!("題 2：依種類回傳升降單位")
    }

    fn tax_per_mille(self) -> i64 {
        todo!("題 2：依種類回傳稅率")
    }
}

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
    // 第 3 天的版本。加上 kind 參數，把 3 換成 kind.tax_per_mille()。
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
}

fn value(price: &Decimal, quantity: i64) -> i64 {
    (price * Decimal::from(quantity)).to_i64().expect("金額放得進 i64")
}

fn main() {
    for (kind, price) in [
        (StockKind::Common, "62.35"),
        (StockKind::Etf, "62.35"),
        (StockKind::Common, "35.12"),
        (StockKind::Etf, "35.12"),
    ] {
        let price: Decimal = price.parse().unwrap();
        let tick = kind.tick(&price);
        let valid = (&price / &tick).is_integer();
        println!("{kind:?} {price} 元：每次跳 {tick} 元，{}", if valid { "可以掛" } else { "不能掛" });
    }

    let price: Decimal = "62.35".parse().unwrap();
    for kind in [StockKind::Common, StockKind::Etf] {
        for side in [Side::Buy, Side::Sell] {
            // 寫好之後，把下面這行改成 Charges::new(side, kind, &price, 1_000)
            let charges = Charges::new(side, &price, 1_000);
            println!("{side:?} 1000 股 {kind:?} @ {price}：{charges:?}");
        }
    }
}
