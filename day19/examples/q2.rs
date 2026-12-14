//! Day 19 題 2 參考解答
//!
//! 執行：cargo run --example q2，登入後打開 http://127.0.0.1:8000/stocks/2301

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
        User::query()
            .filter(User::id.eq(id))
            .lock_for_update()
            .first_or_fail()
            .await
    }

    /// 鎖住使用者以後才檢查現金和股數，兩個同時送出的委託就不會用掉同一筆錢。
    /// 保留現金和存下委託在同一個 transaction 裡：一個失敗，另一個也不算數。
    pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewOrder>) -> laravel::Result<Redirect> {
        let stock = form.stock().await?;

        let order = db::transaction(async |_| {
            let mut user = lock(user.id).await?;
            let charges = form.check(&user, &stock).await?;

            let reserved = match form.side {
                Side::Buy => charges.cost(),
                Side::Sell => 0,
            };

            user.add_cash(-reserved).await?;

            create!(Order {
                user: &user,
                reserved,
                trade_date: Order::next_trade_date()?,
                ..form
            })
            .await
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
