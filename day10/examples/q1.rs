//! Day 10 題 1 參考解答
//!
//! 執行：cargo run --example q1，然後打開
//! http://127.0.0.1:8000/api/charges?side=sell&code=2301&price=985&quantity=1000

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
    let kind = StockKind::from_code(&query.code).or_abort(404)?;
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
