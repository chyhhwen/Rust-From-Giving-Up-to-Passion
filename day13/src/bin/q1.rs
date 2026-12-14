//! Day 13 題 1：用模型新增或改名
//!
//! 執行你的練習：cargo run --bin q1 -- stocks:add 2302 山海電子
//! 參考解答：examples/q1.rs（cargo run --example q1 -- stocks:add 2302 山海電子）
//!
//! 把第 12 天的 stocks:add 改成用 Stock 模型：
//!   1. StockKind::from_code 回傳 None → console.error 印出「{code} 不在我們交易的範圍」，回傳 Ok(())。
//!   2. 用 Stock::query().filter(Stock::code.eq(&code)).first().await? 找找看有沒有這支。
//!   3. 有的話：update!(stock { name: name }).await? 改名，印出「2302 改名：山海電子 → 山海電子工業（id 4）」。
//!      沒有的話：create!(Stock { code: code, name: name, kind: kind }).await? 新增，
//!      印出「已新增 2302 山海電子（id 4，建立時間）」。
//! 提示：update! 要改 stock 本身，所以 match 那裡要寫 Some(mut stock)。
//!       舊名字要在 update! 之前先 clone 起來。
//!       id、created_at、updated_at 不用自己填，create! 會幫你處理。

#![allow(unused_variables, unused_imports)]

use std::process::ExitCode;

use app::models::{Stock, StockKind};
use laravel::console::{Console, command};
use laravel::model::{create, update};

/// 新增一支股票，已經有的話改名字
#[command("stocks:add")]
async fn add_stock(
    /// 代號，例如 2302
    code: String,
    /// 名稱，例如 山海電子
    name: String,
    console: &mut Console,
) -> laravel::Result<()> {
    todo!("題 1：新增或改名")
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
