//! Day 3 題 2 參考解答
//!
//! 執行：cargo run --example q2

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

    /// 買進要付的錢。
    fn cost(&self) -> i64 {
        self.amount + self.fee
    }

    /// 賣出拿到的錢。
    fn proceeds(&self) -> i64 {
        self.amount - self.fee - self.tax
    }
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
    let cost = Charges::new(Side::Buy, price, quantity).cost();
    let mut sell = price.clone();

    // 每次往上跳一個升降單位。注意 tick 要用「現在的賣價」算：跨過 100 元時，單位會從 0.1 變成 0.5。
    while Charges::new(Side::Sell, &sell, quantity).proceeds() <= cost {
        sell = &sell + tick(&sell);
    }

    sell
}

fn main() {
    for (price, quantity) in [("100", 1_000), ("152.5", 1_000), ("9.5", 1_000), ("48.3", 1), ("980", 2_000)] {
        let price: Decimal = price.parse().unwrap();
        let sell = break_even(&price, quantity);
        let rise = (&sell - &price) / &price * Decimal::from(100);
        println!("{price} 元買 {quantity} 股 → 至少要賣 {sell} 元（漲 {}%）", rise.round(2));
    }
}
