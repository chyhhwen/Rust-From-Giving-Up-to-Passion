//! Day 9 題 2 參考解答
//!
//! 執行：cargo run --example q2，然後打開 http://127.0.0.1:8000/kinds/0050

use std::process::ExitCode;

use app::models::StockKind;
use laravel::prelude::*;

/// 說這個代號是哪一種股票。不交易的代號回應 404。
async fn show(Params(code): Params<String>) -> laravel::Result<String> {
    let kind = StockKind::from_code(&code).or_abort(404)?;

    let name = match kind {
        StockKind::Common => "普通股",
        StockKind::Etf => "ETF",
    };

    Ok(format!("{code}：{name}，賣出時的證交稅是千分之 {}。", kind.tax_per_mille()))
}

fn routes(route: &mut Router) {
    route.get("/kinds/{code}", show);
}

fn main() -> ExitCode {
    app::configure()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
