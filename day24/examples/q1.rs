//! Day 24 題 1 參考解答
//!
//! 執行：cargo run --example q1，登入後打開 http://127.0.0.1:8000/dashboard

use std::process::ExitCode;

use laravel::auth::Authenticate;
use laravel::prelude::*;

mod dashboard {
    use app::market;
    use app::models::{Holding, Stock, User};
    use laravel::prelude::*;
    use laravel::view::View;
    use serde::Serialize;

    /// 一筆持股加上它現在的市值。`flatten` 讓模板可以直接寫 `position.quantity`。
    #[derive(Serialize)]
    struct Position {
        value: i64,
        #[serde(flatten)]
        holding: Holding,
    }

    /// 用最新收盤價算的市值，還沒有股價時用成本。要先載入 `stock.latest_price`。
    fn value(holding: &Holding) -> i64 {
        holding
            .stock
            .latest_price
            .as_ref()
            .map(|price| market::value(&price.close, holding.quantity))
            .unwrap_or(holding.cost)
    }

    pub async fn show(user: Authenticated<User>) -> laravel::Result<View> {
        // 持股 → 股票 → 股票的最新股價，三層一次載入。
        let holdings: Vec<Position> = user
            .holdings()
            .with(Holding::stock.with(Stock::latest_price))
            .order_by(Holding::id)
            .get()
            .await?
            .into_iter()
            .map(|holding| Position {
                value: value(&holding),
                holding,
            })
            .collect();

        Ok(view("dashboard", data! { holdings }))
    }
}

fn routes(route: &mut Router) {
    app::routes::web::routes(route);

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
    });
}

fn main() -> ExitCode {
    app::base()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
