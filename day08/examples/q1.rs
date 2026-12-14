//! Day 8 題 1 參考解答
//!
//! 執行：cargo run --example q1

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
    let mut files = Vec::new();
    files.push(download("股價", 2).await);
    files.push(download("公司名稱", 1).await);
    files.push(download("除權息", 1).await);
    files
}

/// 三個一起下載。
async fn all_at_once() -> Vec<String> {
    let (prices, names, dividends) = tokio::join!(
        download("股價", 2),
        download("公司名稱", 1),
        download("除權息", 1),
    );

    vec![prices, names, dividends]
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
