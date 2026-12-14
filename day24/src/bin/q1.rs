//! Day 24 題 1：持股和市值
//!
//! 執行你的練習：cargo run --bin q1，登入後打開 http://127.0.0.1:8000/dashboard
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 路由和模板都準備好了，模板會列出 holdings。完成兩個地方：
//!   1. value：持股的市值 = 最新收盤價 × 股數，用 market::value(&price.close, holding.quantity)。
//!      holding.stock.latest_price 是 Option，還沒有股價時用成本 holding.cost。
//!   2. show：查出自己的持股，一起載入股票和股票的最新股價，照 id 排，
//!      每一筆包成 Position { value: value(&holding), holding }。
//! 提示：要載入兩層：.with(Holding::stock.with(Stock::latest_price))。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code, unused_mut)]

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
        // 題 1-1
        todo!()
    }

    pub async fn show(user: Authenticated<User>) -> laravel::Result<View> {
        // 題 1-2
        let holdings: Vec<Position> = Vec::new();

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
