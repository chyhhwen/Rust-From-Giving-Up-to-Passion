//! Day 11 題 1：手續費試算頁
//!
//! 執行你的練習：cargo run --bin q1，然後打開 http://127.0.0.1:8000/charges
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 模板 resources/views/charges.html 已經寫好，它會用到這些資料：
//!   query    表單送來的參數（每次都要給，表單才會記得剛剛填的值）
//!   message  錯誤訊息（可以沒有）
//!   charges  Charges（可以沒有）
//!   total    買進實際要付、或賣出實際拿到的錢
//! 寫 show：
//!   1. side、price、quantity 有任何一個沒有 → 只給 query（剛打開頁面的時候）。
//!   2. 代號不交易 → 給 query 和 message「這個代號不在我們交易的範圍。」
//!   3. 都有 → 算出 charges 和 total，三個一起給。
//! 提示：view("charges", data! { query, charges, total }) 把資料交給模板。
//!       同名的變數直接寫名字；要換名字或算一下就寫 message => "..."。
//!       let (Some(side), Some(price), Some(quantity)) = (query.side, &query.price, query.quantity) else { ... };

#![allow(unused_variables, unused_imports)]

use std::process::ExitCode;

use app::models::{Charges, Side, StockKind};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

/// 表單送來的參數。第一次打開頁面時什麼都沒有，所以每個欄位都可以沒有。
#[laravel::query]
#[derive(Serialize)]
struct ChargesQuery {
    side: Option<Side>,
    #[default]
    code: String,
    price: Option<Decimal>,
    quantity: Option<i64>,
}

async fn show(Query(query): Query<ChargesQuery>) -> View {
    todo!("題 1：手續費試算頁")
}

fn routes(route: &mut Router) {
    route.get("/charges", show);
}

fn main() -> ExitCode {
    app::configure()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
