//! Day 15 題 1 參考解答
//!
//! 先匯入股價：cargo run --example q1 -- prices:import --file ../data/practice-1.csv（五個檔案都匯入）
//! 執行：cargo run --example q1，然後打開 http://127.0.0.1:8000/stocks

use std::process::ExitCode;

use laravel::prelude::*;

mod stocks {
    use app::models::{DailyPrice, Stock};
    use laravel::prelude::*;
    use laravel::view::View;

    /// 股票列表：每頁 3 支，附上最新的收盤價。
    pub async fn index() -> laravel::Result<View> {
        let stocks = Stock::query()
            .order_by(Stock::code)
            .with(Stock::latest_price)
            .paginate(3)
            .await?;

        Ok(view("stocks.index", data! { stocks }))
    }

    /// 一支股票：網址裡的代號會自動變成 Stock，找不到就是 404。
    pub async fn show(stock: Stock) -> laravel::Result<View> {
        let prices = stock
            .prices()
            .order_by(DailyPrice::date.desc())
            .limit(20)
            .get()
            .await?;

        Ok(view("stocks.show", data! { stock, prices }))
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
