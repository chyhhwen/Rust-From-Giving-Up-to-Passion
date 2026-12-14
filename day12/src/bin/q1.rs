//! Day 12 題 1：新增股票的指令
//!
//! 先建立資料表：cargo run --bin q1 -- migrate
//! 執行你的練習：cargo run --bin q1 -- stocks:add 2301 小島半導體
//! 參考解答：examples/q1.rs（cargo run --example q1 -- stocks:add 2301 小島半導體）
//!
//! 寫 stocks:add 指令：
//!   1. StockKind::from_code 回傳 None → console.error 印出「{code} 不在我們交易的範圍」，回傳 Ok(())。
//!   2. 用 db::table("stocks").insert(values! { ... }) 新增一列，
//!      欄位有 code、name、kind、created_at、updated_at（時間用 laravel::now().timestamp()）。
//!   3. console.success 印出「已新增 2301 小島半導體（Common）」。
//! 提示：values! 跟 data! 不一樣，用冒號：values! { code: &code, name: &name, ... }。
//!       insert 回傳 future，要 .await?。

#![allow(unused_variables, unused_imports)]

use std::process::ExitCode;

use app::models::StockKind;
use laravel::console::{Console, command};
use laravel::db::{self, values};

/// 新增一支股票
#[command("stocks:add")]
async fn add_stock(
    /// 代號，例如 2301
    code: String,
    /// 名稱，例如 小島半導體
    name: String,
    console: &mut Console,
) -> laravel::Result<()> {
    todo!("題 1：新增一支股票")
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            // 讓 Laravel 也在這個檔案裡找 #[command]。src/ 裡的指令不用這行就找得到。
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
