//! Day 15 題 1：股票列表和股票頁
//!
//! 先匯入股價：cargo run --bin q1 -- prices:import --file ../data/practice-1.csv（五個檔案都匯入）
//! 執行你的練習：cargo run --bin q1，然後打開 http://127.0.0.1:8000/stocks
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 模板 resources/views/stocks/index.html 和 show.html 已經寫好了，你要寫兩個 handler：
//!   1. index：Stock::query() 依代號排序，用 .with(Stock::latest_price) 帶上最新的股價，
//!      .paginate(3) 每頁 3 支，交給 view("stocks.index", data! { stocks })。
//!   2. show(stock: Stock)：網址 /stocks/2301 的 2301 會自動變成 Stock（因為 #[model(route_key = "code")]），
//!      找不到會自己回 404。用 stock.prices() 拿最近 20 天（日期大的在前面），
//!      交給 view("stocks.show", data! { stock, prices })。
//! 提示：handler 放在 mod stocks 裡，模板裡的 route("stocks::index") 才找得到它。

#![allow(unused_variables, unused_imports)]

use std::process::ExitCode;

use laravel::prelude::*;

mod stocks {
    use app::models::{DailyPrice, Stock};
    use laravel::prelude::*;
    use laravel::view::View;

    /// 股票列表：每頁 3 支，附上最新的收盤價。
    pub async fn index() -> laravel::Result<View> {
        todo!("題 1：股票列表")
    }

    /// 一支股票和它最近 20 天的股價。
    pub async fn show(stock: Stock) -> laravel::Result<View> {
        todo!("題 1：股票頁")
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
