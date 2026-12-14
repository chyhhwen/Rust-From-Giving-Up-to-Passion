//! Day 24 題 2 參考解答
//!
//! 執行：cargo run --example q2，登入後打開 http://127.0.0.1:8000/dashboard

use std::process::ExitCode;

use laravel::auth::Authenticate;
use laravel::prelude::*;

mod dashboard {
    use app::market;
    use app::models::{Holding, Order, Stock, User};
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

    /// `auth::page(home)`：已經登入的人打開登入、註冊頁時，帶他到這裡。
    #[laravel::auth::page(home)]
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

        let orders = user
            .orders()
            .filter(Order::pending())
            .with(Order::stock)
            .order_by(Order::id.desc())
            .get()
            .await?;

        let cash = user.cash;
        // 等待中的買進委託先扣走的現金，還是自己的錢。
        let reserved: i64 = orders.iter().map(|order| order.reserved).sum();
        let value: i64 = holdings.iter().map(|position| position.value).sum();

        Ok(view(
            "dashboard",
            data! {
                cash,
                reserved,
                value,
                profit => cash + reserved + value - market::STARTING_CASH,
                holdings,
                orders,
            },
        ))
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
        .with_auth(|auth, _| {
            // 讓 Laravel 也在這個檔案裡找 #[laravel::auth::page]。src/ 裡的不用這行就找得到。
            auth.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
