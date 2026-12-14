//! Day 11 題 1 參考解答
//!
//! 執行：cargo run --example q1，然後打開 http://127.0.0.1:8000/charges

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
    let (Some(side), Some(price), Some(quantity)) = (query.side, &query.price, query.quantity) else {
        return view("charges", data! { query });
    };

    let Some(kind) = StockKind::from_code(&query.code) else {
        return view("charges", data! { query, message => "這個代號不在我們交易的範圍。" });
    };

    let charges = Charges::new(side, kind, price, quantity);

    let total = match side {
        Side::Buy => charges.cost(),
        Side::Sell => charges.proceeds(),
    };

    view("charges", data! { query, charges, total })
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
