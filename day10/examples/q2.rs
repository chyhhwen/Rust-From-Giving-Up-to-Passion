//! Day 10 題 2 參考解答
//!
//! 執行：cargo run --example q2，然後打開
//! http://127.0.0.1:8000/api/charges?side=buy&code=2301&price=985.5&quantity=1500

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
    if query.price <= Decimal::from(0) {
        invalid!(price => "價格要大於 0。");
    }

    let tick = kind.tick(&query.price);

    if !(&query.price / &tick).is_integer() {
        invalid!(price => format!("這個價位的價格要是 {tick} 元的倍數。"));
    }

    if query.quantity > 1_000 && query.quantity % 1_000 != 0 {
        invalid!(quantity => "超過 1,000 股時要是 1,000 的倍數，零股請另外下單。");
    }

    Ok(())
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
