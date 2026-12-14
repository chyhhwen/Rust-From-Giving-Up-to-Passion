//! Day 14 題 2：一天的漲跌排行
//!
//! 先匯入：cargo run --example q1 -- prices:import ../data/practice-2.csv
//! 執行你的練習：cargo run --bin q2 -- prices:movers 2026-12-02
//! 參考解答：examples/q2.rs（cargo run --example q2 -- prices:movers 2026-12-02）
//!
//! 1. 寫 percent：漲跌幅 = 漲跌 × 100 ÷ 前一天的收盤價，前一天的收盤價是「收盤價 − 漲跌」。用 .round(2) 取到小數第二位。
//! 2. 查出這天所有的股價，順便把股票一起抓出來：
//!    DailyPrice::query().filter(DailyPrice::date.eq(date)).with(DailyPrice::stock).get().await?
//!    一筆都沒有的話 console.error 印出「2026-12-09 沒有股價，先用 prices:import 匯入」。
//! 3. 依漲跌幅由大到小排序，印出漲最多的三支（只算有漲的）和跌最多的三支（只算有跌的），格式：
//!      「  2603 藍鯨航運 收 54.60（9.86%）」
//! 4. 最後列出鎖漲停、鎖跌停的股票（DailyPrice 有 is_locked_up、is_locked_down）。
//! 提示：由大到小可以用 prices.sort_by_key(|price| std::cmp::Reverse(percent(price)))。
//!       跌最多就是排好的倒過來：prices.iter().rev()。

#![allow(unused_variables, unused_imports, dead_code)]

use std::process::ExitCode;

use app::models::DailyPrice;
use laravel::console::{Console, command};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

/// 漲跌幅，單位是 %，取到小數第二位。
fn percent(price: &DailyPrice) -> Decimal {
    todo!("題 2：算漲跌幅")
}

/// 列出某天漲最多、跌最多的股票，還有鎖漲停、鎖跌停的
#[command("prices:movers")]
async fn movers(
    /// 日期，例如 2026-12-02
    date: Date,
    console: &mut Console,
) -> laravel::Result<()> {
    todo!("題 2：列出漲跌排行")
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
