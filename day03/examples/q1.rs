//! Day 3 題 1 參考解答
//!
//! 執行：cargo run --example q1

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
        let amount = value(price, quantity);
        let minimum_fee = if quantity < 1_000 { 1 } else { 20 };

        Self {
            amount,
            // 0.1425% = 1425 / 1,000,000，先乘再除。
            fee: (amount * 1_425 / 1_000_000).max(minimum_fee),
            tax: match side {
                Side::Buy => 0,
                Side::Sell => amount * 3 / 1_000,
            },
        }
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
