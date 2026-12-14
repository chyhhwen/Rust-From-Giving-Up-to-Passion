//! Day 8 題 2：同時讀五份檔案
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! count_rows 已經寫好：用 tokio::fs 讀一份練習檔，回傳有幾支股票。
//! 在 main 裡：
//! 1. 對 practice-1.csv ～ practice-5.csv，還有不存在的 practice-9.csv，各 spawn 一個工作，
//!    工作回傳 (檔名, count_rows 的結果)。
//! 2. 用 join_next 收回所有結果，照檔名排序後印出；讀不到的印出錯誤。
//! 提示：spawn 的工作可能比 main 活得久，所以不能借用 main 裡的變數。
//!       用 async move { ... } 把檔名搬進工作裡。
//!       join_next 回傳 Option<Result<...>>，外層 Result 是「工作有沒有 panic」。

#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

use tokio::task::JoinSet;

/// 讀 `data` 資料夾裡的一份練習檔，回傳有幾支股票（扣掉第一列的欄位名稱）。
async fn count_rows(name: String) -> std::io::Result<usize> {
    let path = format!("{}/../data/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = tokio::fs::read_to_string(path).await?;

    Ok(text.lines().count() - 1)
}

#[tokio::main]
async fn main() {
    todo!("題 2：同時讀五份檔案")
}
