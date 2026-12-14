//! Day 5 題 1：買進的撮合規則
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 寫 Order::fill_price(&self, day: &DailyPrice) -> Option<Decimal>，先只處理買進：
//!   委託的股數比當天成交量還多 → None（不做部分成交）
//!   開盤價 <= 限價 → 用開盤價成交（一開盤就買得到，而且比你願意付的便宜）
//!   最低價 <= 限價 → 用限價成交（盤中跌到你的價格才買到）
//!   其他           → None（價格從來沒有到過）
//! 賣出的部分題 2 再寫，現在先寫 Side::Sell => None。
//! 提示：Decimal 可以直接比大小：day.open <= self.price。
//!       回傳 Decimal 時要 .clone()，因為 day 只是借來的。

#![allow(unused_variables, dead_code)]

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
        todo!("題 1：買進的撮合規則")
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
