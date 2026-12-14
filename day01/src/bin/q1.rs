//! Day 1 題 1：用整數算錢
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 股價用「分」（1 元 = 100 分）存成整數，例如 152.5 元是 15250 分。
//! 寫 fn value(price_cents: i64, quantity: i64) -> i64：
//!   回傳 quantity 股、每股 price_cents 分，總共值多少「元」，不到 1 元的部分無條件捨去。
//! 提示：先乘再除。先把 price_cents 除以 100 的話，152.5 元的 0.5 元就不見了。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

fn value(price_cents: i64, quantity: i64) -> i64 {
    todo!("題 1：算出總共值多少元")
}

fn main() {
    // 先看看用小數算錢會怎樣。
    let total: f64 = 0.1 + 0.2;
    println!("0.1 + 0.2 = {total}");
    println!("0.1 + 0.2 == 0.3？{}", total == 0.3);

    let price = 4.35_f64;
    println!("4.35 元換成分：{} → 轉成整數變成 {}", price * 100.0, (price * 100.0) as i64);

    for (price_cents, quantity) in [(15250, 1000), (15230, 1000), (1525, 37), (98000, 1)] {
        println!(
            "{quantity} 股 × {}.{:02} 元 = {} 元",
            price_cents / 100,
            price_cents % 100,
            value(price_cents, quantity)
        );
    }
}
