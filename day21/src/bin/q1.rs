//! Day 21 題 1：加入自選、取消自選
//!
//! 執行你的練習：cargo run --bin q1 -- migrate，再 cargo run --bin q1，登入後打開 http://127.0.0.1:8000/stocks/2301
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 今天多了 stock_user 這張表，User 也多了 watched_stocks。把三個地方補起來：
//!   1. stocks::show 多傳 watched：這支股票在不在自選股裡。
//!      用 user.watched_stocks().query().filter(Stock::id.eq(stock.id)).exists().await?。
//!      模板看到 watched 才會顯示「加入自選」或「取消自選」的按鈕。
//!   2. watch::store：把這支股票加進自選，完成後 Redirect::back()。按鈕連按兩次也不能出錯。
//!   3. watch::destroy：user.watched_stocks().detach(&stock).await?，完成後 Redirect::back()。
//! 提示：attach 按第二次會撞到 stock_user 的唯一索引。
//!       db::table("stock_user").insert_or_ignore(values! { user_id: …, stock_id: … }) 已經有了就不理它。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code)]

use std::process::ExitCode;

use laravel::auth::Authenticate;
use laravel::prelude::*;

mod stocks {
    use app::models::{DailyPrice, Stock, User};
    use laravel::prelude::*;
    use laravel::view::View;

    /// 股票頁多帶一個 watched：這支股票在不在自選股裡。
    pub async fn show(user: Authenticated<User>, stock: Stock) -> laravel::Result<View> {
        let prices = stock
            .prices()
            .order_by(DailyPrice::date.desc())
            .limit(20)
            .get()
            .await?;

        // 題 1-1：查出 watched，再放進下面的 data!。
        let watched = false;

        let sellable = user.sellable(&stock).await?;

        Ok(view(
            "stocks.show",
            data! { stock, prices, sellable, cash => user.cash },
        ))
    }
}

mod watch {
    use app::models::{Stock, User};
    use laravel::db::{self, values};
    use laravel::prelude::*;

    /// 加入自選。按兩次也不能出錯。
    pub async fn store(user: Authenticated<User>, stock: Stock) -> laravel::Result<Redirect> {
        // 題 1-2
        todo!()
    }

    /// 取消自選：只刪掉 stock_user 裡的那一列，股票本身不會動。
    pub async fn destroy(user: Authenticated<User>, stock: Stock) -> laravel::Result<Redirect> {
        // 題 1-3
        todo!()
    }
}

fn routes(route: &mut Router) {
    use app::http::handlers::{order_previews, orders, welcome};

    route.get("/", welcome::show);
    app::routes::web::members(route);

    route.middleware(Authenticate).group(|route| {
        route.get("/stocks", app::http::handlers::stocks::index);
        route.get("/stocks/{stock}", stocks::show);
        route.post("/stocks/{stock}/watch", watch::store);
        route.delete("/stocks/{stock}/watch", watch::destroy);

        route.post("/order-previews", order_previews::store);
        route.get("/orders", orders::index);
        route.post("/orders", orders::store);
        route.delete("/orders/{order}", orders::destroy);
    });
}

fn main() -> ExitCode {
    app::base()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
