//! Day 1 題 2：加上千分位
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 寫 fn format_twd(amount: i64) -> String，每三位數加一個逗號：
//!   1234567 → "1,234,567"，-20 → "-20"，0 → "0"
//! 提示：先用 amount.unsigned_abs() 拿到不含負號的數字，轉成字串後一個字一個字複製，
//!       「剩下的位數是 3 的倍數」而且不是第一個字時，先放一個逗號。最後再把負號補回去。

#![allow(unused_variables, dead_code)]

fn format_twd(amount: i64) -> String {
    todo!("題 2：加上千分位")
}

fn main() {
    for amount in [0, 20, 999, 1_000, 152_717, 1_000_000, -1_786, i64::MIN] {
        println!("{amount} → {}", format_twd(amount));
    }
}
