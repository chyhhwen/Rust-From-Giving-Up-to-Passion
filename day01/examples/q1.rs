//! Day 1 題 1 參考解答
//!
//! 執行：cargo run --example q1

fn value(price_cents: i64, quantity: i64) -> i64 {
    // 先乘再除：15250 × 1000 / 100 = 152500。整數除法會自動把小數捨去。
    price_cents * quantity / 100
}

fn main() {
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
