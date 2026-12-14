//! Day 12 題 2：列出股票的指令
//!
//! 執行你的練習：cargo run --bin q2 -- stocks:list
//!               cargo run --bin q2 -- stocks:list --etf
//! 參考解答：examples/q2.rs（cargo run --example q2 -- stocks:list）
//!
//! 寫 stocks:list 指令：
//!   1. 從 stocks 表選出 code、name、kind，照 code 排序。
//!   2. 有 --etf 的話，只要 kind 是 StockKind::Etf 的。
//!   3. 每支股票印一行「2301 小島半導體（Common）」，最後印「共 N 支」。
//! 提示：let mut query = db::table("stocks").select([...]).order_by(col("code").asc());
//!       條件用 query = query.filter(col("kind").eq(...))；最後 query.get().await? 拿到 Vec<StockRow>。
//!       console.line 印一般的文字，console.info 印提示。

#![allow(unused_variables, unused_imports, dead_code)]

use std::process::ExitCode;

use app::models::StockKind;
use laravel::console::{Console, command};
use laravel::db::{self, col};

/// stocks 表的一列，只拿我們要的欄位。
#[derive(db::FromRow)]
struct StockRow {
    code: String,
    name: String,
    kind: StockKind,
}

/// 列出資料庫裡的股票
#[command("stocks:list")]
async fn list_stocks(
    /// 只列出 ETF
    #[arg(long)]
    etf: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    todo!("題 2：列出股票")
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
