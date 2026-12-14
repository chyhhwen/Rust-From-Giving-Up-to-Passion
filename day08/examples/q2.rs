//! Day 8 題 2 參考解答
//!
//! 執行：cargo run --example q2

use tokio::task::JoinSet;

/// 讀 `data` 資料夾裡的一份練習檔，回傳有幾支股票（扣掉第一列的欄位名稱）。
async fn count_rows(name: String) -> std::io::Result<usize> {
    let path = format!("{}/../data/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = tokio::fs::read_to_string(path).await?;

    Ok(text.lines().count() - 1)
}

#[tokio::main]
async fn main() {
    let mut tasks = JoinSet::new();

    for number in [1, 2, 3, 4, 5, 9] {
        let name = format!("practice-{number}.csv");

        tasks.spawn(async move {
            let rows = count_rows(name.clone()).await;
            (name, rows)
        });
    }

    let mut results = Vec::new();

    while let Some(finished) = tasks.join_next().await {
        results.push(finished.expect("讀檔的工作不會 panic"));
    }

    results.sort_by(|a, b| a.0.cmp(&b.0));

    for (name, rows) in results {
        match rows {
            Ok(rows) => println!("{name}：{rows} 支股票"),
            Err(error) => println!("{name}：讀不到（{error}）"),
        }
    }
}
