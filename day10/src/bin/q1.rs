//! Day 10 題 1：手續費 API
//!
//! 執行你的練習：cargo run --bin q1，然後打開
//! http://127.0.0.1:8000/api/charges?side=sell&code=2301&price=985&quantity=1000
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! ChargesQuery（網址問號後面的參數）和 ChargesResponse（回應的 JSON）已經寫好。
//! 寫 charges：
//!   1. 用 StockKind::from_code 找出種類，不交易的代號回應 404。
//!   2. 用 Charges::new 算出金額、手續費和證交稅。
//!   3. total：買進是 charges.cost()，賣出是 charges.proceeds()。
//!   4. 回傳 Json(ChargesResponse { ... })。
//! 參數少了、或格式不對（例如 side=hold），Laravel 會自己回應 400，不用你處理。

#![allow(unused_variables, unused_imports, dead_code)]

use std::process::ExitCode;

use app::models::{Charges, Side, StockKind};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::Serialize;

/// 網址問號後面的參數。
#[laravel::query]
struct ChargesQuery {
    side: Side,
    code: String,
    price: Decimal,
    #[validate(min_value(1))]
    quantity: i64,
}

/// 回應的 JSON。
#[derive(Serialize)]
struct ChargesResponse {
    kind: StockKind,
    charges: Charges,
    /// 買進要付、或賣出拿到的錢。
    total: i64,
}

async fn charges(Query(query): Query<ChargesQuery>) -> laravel::Result<Json<ChargesResponse>> {
    todo!("題 1：算手續費")
}

fn api(route: &mut Router) {
    route.get("/charges", charges);
}

fn main() -> ExitCode {
    app::configure()
        .with_routing(|routing, _| {
            routing.api(api);
        })
        .run()
}
