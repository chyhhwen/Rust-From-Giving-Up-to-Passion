//! Day 8 題 1：一個接一個，還是一起來
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! download 已經寫好：它假裝從網路下載檔案，等幾秒鐘再回傳檔名。
//! 1. one_by_one：依序下載「股價」（2 秒）、「公司名稱」（1 秒）、「除權息」（1 秒），全部放進 Vec。
//! 2. all_at_once：用 tokio::join! 同時下載這三個，回傳一樣的 Vec。
//! 跑跑看，兩種各花幾秒？
//! 提示：async fn 呼叫完只是得到一個「還沒開始的工作」，要 .await 才會真的去做。
//!       tokio::join!(a, b, c) 同時 .await 三個工作，回傳 (a 的結果, b 的結果, c 的結果)。

#![allow(unused_variables, dead_code, unused_mut)]

use std::time::{Duration, Instant};

/// 假裝從網路下載一份檔案：等 `seconds` 秒，回傳檔名。
async fn download(name: &str, seconds: u64) -> String {
    println!("  開始下載 {name}");
    tokio::time::sleep(Duration::from_secs(seconds)).await;
    println!("  {name} 下載完了");
    name.to_owned()
}

/// 一個接一個下載。
async fn one_by_one() -> Vec<String> {
    todo!("題 1：一個接一個")
}

/// 三個一起下載。
async fn all_at_once() -> Vec<String> {
    todo!("題 1：一起下載")
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    println!("一個接一個：");
    let files = one_by_one().await;
    println!("拿到 {files:?}，花了 {:.1} 秒", start.elapsed().as_secs_f64());

    let start = Instant::now();
    println!("一起下載：");
    let files = all_at_once().await;
    println!("拿到 {files:?}，花了 {:.1} 秒", start.elapsed().as_secs_f64());
}
