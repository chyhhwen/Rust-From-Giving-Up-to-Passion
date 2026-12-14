//! Day 15 題 2：搜尋股票
//!
//! 執行你的練習：cargo run --bin q2，然後打開 http://127.0.0.1:8000/stocks?q=小
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 把題 1 的列表加上搜尋：
//!   1. 寫 StockFilters：#[laravel::query]、#[derive(Serialize)]，一個欄位 q: String，
//!      加上 #[default] 和 #[validate(max_length(50))]。
//!   2. index 多收一個 Query(filters): Query<StockFilters>，
//!      .filter(Stock::code.starts_with(&filters.q) | Stock::name.contains(&filters.q))。
//!   3. 分頁後面加 .with_query_string()，第 2 頁的連結才會留著 ?q=。
//!   4. data! 裡多傳 filters，模板看到它才會顯示搜尋框。
//! 提示：show 和題 1 一樣，可以直接抄過來。

#![allow(unused_variables, unused_imports)]

use std::process::ExitCode;

use laravel::prelude::*;

mod stocks {
    use app::models::{DailyPrice, Stock};
    use laravel::prelude::*;
    use laravel::view::View;
    use serde::Serialize;

    // 題 2：在這裡寫 StockFilters

    /// 股票列表：代號開頭是 q，或名稱裡有 q。
    pub async fn index() -> laravel::Result<View> {
        todo!("題 2：可以搜尋的股票列表")
    }

    /// 一支股票和它最近 20 天的股價。
    pub async fn show(stock: Stock) -> laravel::Result<View> {
        todo!("題 2：跟題 1 一樣")
    }
}

fn routes(route: &mut Router) {
    route.get("/stocks", stocks::index);
    route.get("/stocks/{stock}", stocks::show);
}

fn main() -> ExitCode {
    app::configure()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
