//! Day 10 題 2：不合規則的委託
//!
//! 執行你的練習：cargo run --bin q2，然後打開
//! http://127.0.0.1:8000/api/charges?side=buy&code=2301&price=985.5&quantity=1500
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 題 1 的答案已經在下面了，它會呼叫 check。寫 check，依序檢查：
//!   1. 價格 <= 0 → price 欄位的錯誤「價格要大於 0。」
//!   2. 價格不是升降單位的倍數 → price「這個價位的價格要是 {tick} 元的倍數。」
//!   3. 超過 1,000 股但不是 1,000 的倍數 → quantity「超過 1,000 股時要是 1,000 的倍數，零股請另外下單。」
//!   都沒問題就回傳 Ok(())。
//! 提示：invalid!(price => "訊息") 會立刻回傳一個欄位錯誤，API 會回應 422 和 JSON。
//!       第 2 天：(&price / &tick).is_integer() 判斷是不是倍數。

#![allow(unused_variables, unused_imports)]

use std::process::ExitCode;

use app::models::{Charges, Side, StockKind};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::invalid;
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

/// 用證交所的規則檢查價格和股數。
fn check(query: &ChargesQuery, kind: StockKind) -> laravel::Result<()> {
    todo!("題 2：用證交所的規則檢查")
}

async fn charges(Query(query): Query<ChargesQuery>) -> laravel::Result<Json<ChargesResponse>> {
    let kind = StockKind::from_code(&query.code).or_abort(404)?;
    check(&query, kind)?;

    let charges = Charges::new(query.side, kind, &query.price, query.quantity);

    let total = match query.side {
        Side::Buy => charges.cost(),
        Side::Sell => charges.proceeds(),
    };

    Ok(Json(ChargesResponse { kind, charges, total }))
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
