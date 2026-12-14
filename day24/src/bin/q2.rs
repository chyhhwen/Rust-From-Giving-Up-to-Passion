//! Day 24 題 2：資產總覽，登入後的首頁
//!
//! 執行你的練習：cargo run --bin q2，登入後打開 http://127.0.0.1:8000/dashboard
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 題 1 的答案已經在下面了。今天把資產頁做完：
//!   1. 查出自己等待中的委託（Order::pending()），載入股票，新的在上面。
//!   2. 算出四個數字：cash（user.cash）、reserved（等待中委託的 reserved 加總）、
//!      value（持股市值加總）、profit（三個加起來減掉 market::STARTING_CASH）。
//!   3. data! 多傳 cash、reserved、value、profit、orders，模板就會顯示上面的卡片和委託。
//!   4. 在 show 上面加 #[laravel::auth::page(home)]，登入的人打開 /login、/register 會被帶到這裡。
//! 提示：main 裡的 auth.discover 已經寫好了，少了它，第 4 點不會有效果。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code, unused_mut)]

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

    // 題 2-4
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

        // 題 2-1 到 2-3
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
        .with_auth(|auth, _| {
            // 讓 Laravel 也在這個檔案裡找 #[laravel::auth::page]。src/ 裡的不用這行就找得到。
            auth.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
