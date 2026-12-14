//! Day 21 題 1 參考解答
//!
//! 執行：cargo run --example q1 -- migrate，再 cargo run --example q1，登入後打開 http://127.0.0.1:8000/stocks/2301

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

        let watched = user
            .watched_stocks()
            .query()
            .filter(Stock::id.eq(stock.id))
            .exists()
            .await?;

        let sellable = user.sellable(&stock).await?;

        Ok(view(
            "stocks.show",
            data! { stock, prices, watched, sellable, cash => user.cash },
        ))
    }
}

mod watch {
    use app::models::{Stock, User};
    use laravel::db::{self, values};
    use laravel::prelude::*;

    /// 加入自選。按兩次時 `attach` 會因為重複而失敗，所以用 insert_or_ignore：已經有了就不理它。
    pub async fn store(user: Authenticated<User>, stock: Stock) -> laravel::Result<Redirect> {
        db::table("stock_user")
            .insert_or_ignore(values! { user_id: user.id, stock_id: stock.id })
            .await?;

        Ok(Redirect::back())
    }

    /// 取消自選：只刪掉 stock_user 裡的那一列，股票本身不會動。
    pub async fn destroy(user: Authenticated<User>, stock: Stock) -> laravel::Result<Redirect> {
        user.watched_stocks().detach(&stock).await?;

        Ok(Redirect::back())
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
