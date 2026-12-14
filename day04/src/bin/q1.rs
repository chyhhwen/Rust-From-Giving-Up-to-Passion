//! Day 4 題 1：看代號分辨股票種類
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 寫 StockKind::from_code(code: &str) -> Option<StockKind>：
//!   1. 先把字尾的 A、L、R、T、U 去掉（code.trim_end_matches([...])），剩下的叫 digits。
//!   2. digits 不是全部數字 → None（例如 2881A、00710B）
//!   3. digits 以 "00" 開頭 → Some(Etf)（例如 0050、00632R）
//!   4. 4 位數、沒有字尾、不以 0 開頭、不以 91 開頭 → Some(Common)
//!   5. 其他 → None（例如 91 開頭的存託憑證、01001T 這種 6 位數的）
//! 提示：digits.bytes().all(|b| b.is_ascii_digit()) 檢查是不是全部數字。
//!       bool 的 then_some(x)：true 變成 Some(x)，false 變成 None。

#![allow(unused_variables, dead_code)]

#[derive(Clone, Copy, Debug, PartialEq)]
enum StockKind {
    Common,
    Etf,
}

impl StockKind {
    fn from_code(code: &str) -> Option<Self> {
        todo!("題 1：看代號分辨股票種類")
    }
}

fn main() {
    for code in [
        "2301", "1216", "8996", "0050", "0099", "006208", "00632R", "00635U", "00400A", "9105", "910322", "2881A",
        "00710B", "01001T", "020011", "",
    ] {
        println!("{code:>7} → {:?}", StockKind::from_code(code));
    }
}
