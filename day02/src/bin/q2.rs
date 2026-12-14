//! Day 2 題 2：檢查委託價
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 寫 fn check_price(price: &Decimal) -> Result<(), String>，依序檢查：
//!   不大於 0          → Err("價格要大於 0。")
//!   超過兩位小數       → Err("價格最多兩位小數。")
//!   不是升降單位的倍數 → Err("這個價位的價格要是 0.5 元的倍數。")（0.5 換成那個價位的升降單位）
//!   其他              → Ok(())
//! 提示：price.fractional_digit_count() 是小數有幾位（"1.50" 算兩位）。
//!       「是不是倍數」：(price / tick).is_integer()。
//!       tick 函式已經幫你寫好了，跟題 1 的答案一樣。

#![allow(unused_variables, dead_code)]

use laravel::numeric::Decimal;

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

fn check_price(price: &Decimal) -> Result<(), String> {
    todo!("題 2：檢查委託價")
}

fn main() {
    for text in ["152.5", "152.3", "152.50", "0", "-5", "9.999", "49.95", "49.97", "1005", "1003"] {
        let price: Decimal = text.parse().unwrap();
        println!("{text:>7} → {:?}", check_price(&price));
    }
}
