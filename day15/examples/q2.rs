//! Day 15 題 2 參考解答
//!
//! 執行：cargo run --example q2，然後打開 http://127.0.0.1:8000/stocks?q=小

use std::process::ExitCode;

use laravel::prelude::*;

mod stocks {
    use app::models::{DailyPrice, Stock};
    use laravel::prelude::*;
    use laravel::view::View;
    use serde::Serialize;

    /// 股票列表的搜尋條件，從網址的 `?q=` 來。只有股票代號和名稱，不是個資，可以放在網址。
    #[laravel::query]
    #[derive(Serialize)]
    pub struct StockFilters {
        #[default]
        #[validate(max_length(50))]
        q: String,
    }

    /// 股票列表：代號開頭是 q，或名稱裡有 q。
    pub async fn index(Query(filters): Query<StockFilters>) -> laravel::Result<View> {
        let stocks = Stock::query()
            .filter(Stock::code.starts_with(&filters.q) | Stock::name.contains(&filters.q))
            .order_by(Stock::code)
            .with(Stock::latest_price)
            .paginate(3)
            .await?
            .with_query_string();

        Ok(view("stocks.index", data! { stocks, filters }))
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
