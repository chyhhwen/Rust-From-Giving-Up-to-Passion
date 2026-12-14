//! Day 5 題 2 參考解答
//!
//! 執行：cargo run --example q2

#![allow(dead_code)] // close 今天還用不到

use laravel::numeric::Decimal;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Side {
    Buy,
    Sell,
}

/// 一支股票一天的價格。
struct DailyPrice {
    open: Decimal,
    high: Decimal,
    low: Decimal,
    close: Decimal,
    /// 跟前一天收盤價比，漲（正）或跌（負）了多少。
    change: Decimal,
    /// 這天總共成交了幾股。
    volume: i64,
}

/// 一筆限價委託。
struct Order {
    side: Side,
    price: Decimal,
    quantity: i64,
}

fn d(text: &str) -> Decimal {
    text.parse().unwrap()
}

/// 開 100、最高 105、最低 95、收 102，成交 1,000,000 股的一天。
fn normal_day() -> DailyPrice {
    DailyPrice { open: d("100"), high: d("105"), low: d("95"), close: d("102"), change: d("2"), volume: 1_000_000 }
}

/// 開盤就漲停、一整天都是同一個價格的一天。
fn limit_up_day() -> DailyPrice {
    DailyPrice { open: d("54.6"), high: d("54.6"), low: d("54.6"), close: d("54.6"), change: d("4.9"), volume: 31_637_000 }
}

/// 開盤就跌停、一整天都是同一個價格的一天。
fn limit_down_day() -> DailyPrice {
    DailyPrice { open: d("7.95"), high: d("7.95"), low: d("7.95"), close: d("7.95"), change: d("-0.88"), volume: 1_187_000 }
}

impl DailyPrice {
    /// 整天只有一個上漲的價格，像是鎖漲停、沒有人賣。
    fn is_locked_up(&self) -> bool {
        self.high == self.low && self.change > Decimal::from(0)
    }

    /// 整天只有一個下跌的價格，像是鎖跌停、沒有人買。
    fn is_locked_down(&self) -> bool {
        self.high == self.low && self.change < Decimal::from(0)
    }
}

impl Order {
    fn fill_price(&self, day: &DailyPrice) -> Option<Decimal> {
        if self.quantity > day.volume {
            return None;
        }

        match self.side {
            Side::Buy if day.is_locked_up() => None,
            Side::Buy if day.open <= self.price => Some(day.open.clone()),
            Side::Buy if day.low <= self.price => Some(self.price.clone()),
            Side::Sell if day.is_locked_down() => None,
            Side::Sell if day.open >= self.price => Some(day.open.clone()),
            Side::Sell if day.high >= self.price => Some(self.price.clone()),
            _ => None,
        }
    }
}

fn main() {
    let cases = [
        ("平常的一天", normal_day(), Side::Sell, "98"),
        ("平常的一天", normal_day(), Side::Sell, "104.5"),
        ("平常的一天", normal_day(), Side::Sell, "105.5"),
        ("鎖漲停", limit_up_day(), Side::Buy, "60"),
        ("鎖漲停", limit_up_day(), Side::Sell, "54"),
        ("鎖跌停", limit_down_day(), Side::Sell, "7"),
        ("鎖跌停", limit_down_day(), Side::Buy, "8"),
    ];

    for (name, day, side, price) in cases {
        let order = Order { side, price: d(price), quantity: 1_000 };
        let result = match order.fill_price(&day) {
            Some(filled) => format!("成交在 {filled}"),
            None => "沒成交".to_owned(),
        };
        println!("{name}（開 {} 高 {} 低 {}）：{side:?} 限價 {price} → {result}", day.open, day.high, day.low);
    }
}
