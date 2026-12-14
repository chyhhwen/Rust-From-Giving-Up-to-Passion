//! Day 4 題 2 參考解答
//!
//! 執行：cargo run --example q2

use laravel::numeric::Decimal;

#[derive(Clone, Copy, Debug, PartialEq)]
enum StockKind {
    Common,
    Etf,
}

impl StockKind {
    fn tick(self, price: &Decimal) -> Decimal {
        let cents = match (self, price.to_i64().unwrap_or(i64::MAX)) {
            (Self::Common, ..10) => 1,
            (Self::Common, ..50) => 5,
            (Self::Common, ..100) => 10,
            (Self::Common, ..500) => 50,
            (Self::Common, ..1_000) => 100,
            (Self::Common, _) => 500,
            (Self::Etf, ..50) => 1,
            (Self::Etf, _) => 5,
        };

        Decimal::from(cents) / Decimal::from(100)
    }

    fn tax_per_mille(self) -> i64 {
        match self {
            Self::Common => 3,
            Self::Etf => 1,
        }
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
    fn new(side: Side, kind: StockKind, price: &Decimal, quantity: i64) -> Self {
        let amount = value(price, quantity);
        let minimum_fee = if quantity < 1_000 { 1 } else { 20 };

        Self {
            amount,
            fee: (amount * 1_425 / 1_000_000).max(minimum_fee),
            tax: match side {
                Side::Buy => 0,
                Side::Sell => amount * kind.tax_per_mille() / 1_000,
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
            let charges = Charges::new(side, kind, &price, 1_000);
            println!("{side:?} 1000 股 {kind:?} @ {price}：{charges:?}");
        }
    }
}
