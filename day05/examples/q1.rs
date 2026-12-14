//! Day 5 題 1 參考解答
//!
//! 執行：cargo run --example q1

#![allow(dead_code)] // close、change 今天還用不到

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

impl Order {
    fn fill_price(&self, day: &DailyPrice) -> Option<Decimal> {
        // 一天只成交了這麼多股，委託比這還多的話，不可能全部買到。這裡不做部分成交。
        if self.quantity > day.volume {
            return None;
        }

        match self.side {
            Side::Buy if day.open <= self.price => Some(day.open.clone()),
            Side::Buy if day.low <= self.price => Some(self.price.clone()),
            Side::Buy => None,
            Side::Sell => None,
        }
    }
}

fn main() {
    let day = normal_day();
    println!("今天：開 {} 高 {} 低 {} 收 {}，成交 {} 股", day.open, day.high, day.low, day.close, day.volume);

    for (price, quantity) in [("103", 1_000), ("100", 1_000), ("96", 1_000), ("95", 2_000), ("94.9", 1_000), ("103", 2_000_000)] {
        let order = Order { side: Side::Buy, price: d(price), quantity };
        match order.fill_price(&day) {
            Some(filled) => println!("買 {quantity} 股、限價 {price} → 成交在 {filled}"),
            None => println!("買 {quantity} 股、限價 {price} → 沒成交"),
        }
    }
}
