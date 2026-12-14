//! Day 1 題 2 參考解答
//!
//! 執行：cargo run --example q2

fn format_twd(amount: i64) -> String {
    // unsigned_abs 回傳 u64，連 i64::MIN 都放得下；用 abs() 的話 i64::MIN 會溢位。
    let digits = amount.unsigned_abs().to_string();
    let mut text = String::new();

    for (i, digit) in digits.chars().enumerate() {
        // 還剩 digits.len() - i 位數；剩 3 的倍數時，前面要有一個逗號。
        if i > 0 && (digits.len() - i) % 3 == 0 {
            text.push(',');
        }
        text.push(digit);
    }

    if amount < 0 { format!("-{text}") } else { text }
}

fn main() {
    for amount in [0, 20, 999, 1_000, 152_717, 1_000_000, -1_786, i64::MIN] {
        println!("{amount} → {}", format_twd(amount));
    }
}
