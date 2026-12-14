//! Day 2 題 1 參考解答
//!
//! 執行：cargo run --example q1

use laravel::numeric::Decimal;

fn tick(price: &Decimal) -> Decimal {
    // 先決定是幾分錢：整數比較好寫 match，也不用擔心小數比大小。
    let cents = match price.to_i64().unwrap_or(i64::MAX) {
        ..10 => 1,
        ..50 => 5,
        ..100 => 10,
        ..500 => 50,
        ..1_000 => 100,
        _ => 500,
    };

    // 1 / 100 在十進位裡是精確的 0.01，不會像 f64 一樣有誤差。
    Decimal::from(cents) / Decimal::from(100)
}

fn main() {
    for text in ["9.99", "10", "49.95", "50", "152.5", "499.5", "500", "980", "1000", "2215"] {
        let price: Decimal = text.parse().unwrap();
        println!("{text:>7} 元 → 每次跳 {} 元", tick(&price));
    }
}
