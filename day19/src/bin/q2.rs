//! Day 19 題 2：下單也要鎖
//!
//! 執行你的練習：cargo run --bin q2，再開另一個終端機跑
//!   bash race.sh ming@example.com password123 6201 8.02 1000
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 下面的 orders::store 是第 18 天的寫法。race.sh 會同時送兩筆一樣的買進，
//! 選一個「一筆買得起、兩筆買不起」的股票和股數，先看看現金會不會變成負的。然後：
//!   1. 寫 lock(id)，跟題 1 一樣。
//!   2. 把「鎖住使用者、檢查、保留現金、create! 委託」包進同一個 db::transaction。
//! 再跑一次 race.sh，應該只會扣一次錢。到 http://127.0.0.1:8000/stocks/6201 看看現金。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code)]

use std::process::ExitCode;

use laravel::auth::Authenticate;
use laravel::prelude::*;

mod orders {
    use app::http::handlers::orders::NewOrder;
    use app::models::{Order, Side, User};
    use laravel::db;
    use laravel::model::create;
    use laravel::prelude::*;

    /// 讀出使用者並鎖住這一列，直到 transaction 結束。
    async fn lock(id: i64) -> laravel::Result<User> {
        // 題 2-1
        todo!()
    }

    /// 鎖住使用者以後才檢查現金和股數，兩個同時送出的委託就不會用掉同一筆錢。
    /// 保留現金和存下委託在同一個 transaction 裡：一個失敗，另一個也不算數。
    pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewOrder>) -> laravel::Result<Redirect> {
        let stock = form.stock().await?;

        // 題 2-2：從這裡到 create! 包進同一個 db::transaction，使用者改用 lock 讀。
        let Authenticated(mut user) = user;
        let charges = form.check(&user, &stock).await?;

        let reserved = match form.side {
            Side::Buy => charges.cost(),
            Side::Sell => 0,
        };

        user.add_cash(-reserved).await?;

        let order = create!(Order {
            user: &user,
            reserved,
            trade_date: Order::next_trade_date()?,
            ..form
        })
        .await?;

        let status = format!("委託已送出，{} 開盤後用當天的股價撮合。", order.trade_date);

        Ok(Redirect::back().with("status", status))
    }
}

fn routes(route: &mut Router) {
    use app::http::handlers::{order_previews, stocks, welcome};

    route.get("/", welcome::show);
    app::routes::web::members(route);

    route.middleware(Authenticate).group(|route| {
        route.get("/stocks", stocks::index);
        route.get("/stocks/{stock}", stocks::show);
        route.post("/order-previews", order_previews::store);
        route.post("/orders", orders::store);
    });
}

fn main() -> ExitCode {
    app::base()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
