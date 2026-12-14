//! Day 21 題 2 參考解答
//!
//! 執行：cargo run --example q2，登入後打開 http://127.0.0.1:8000/stocks?watched=1

use std::process::ExitCode;

use laravel::auth::Authenticate;
use laravel::prelude::*;

mod stocks {
    use app::actions::prices;
    use app::models::{DailyPrice, Stock, User};
    use laravel::prelude::*;
    use laravel::view::View;
    use serde::Serialize;

    /// 多一個 `?watched=1`：勾了就只看自選股。
    #[laravel::query]
    #[derive(Serialize)]
    pub struct StockFilters {
        #[default]
        #[validate(max_length(50))]
        q: String,
        #[default]
        watched: bool,
    }

    pub async fn index(user: Authenticated<User>, Query(filters): Query<StockFilters>) -> laravel::Result<View> {
        // 自選股的 id 先撈出來，畫面上的 ★ 和篩選都用它。
        let watched = user.watched_stocks().query().pluck(Stock::id).await?;

        let mut stocks = Stock::query()
            .filter(Stock::code.starts_with(&filters.q) | Stock::name.contains(&filters.q))
            .filter(filters.watched.then(|| Stock::id.is_in(&watched)));

        // 最近一天成交量大的排前面。
        if let Some(latest_date) = prices::latest_date().await? {
            stocks = stocks
                .left_join(
                    "daily_prices",
                    DailyPrice::stock_id.eq(Stock::id) & DailyPrice::date.eq(latest_date),
                )
                .order_by(DailyPrice::volume.desc());
        }

        let stocks = stocks
            .order_by(Stock::code)
            .with(Stock::latest_price)
            .paginate(50)
            .await?
            .with_query_string();

        Ok(view("stocks.index", data! { stocks, filters, watched }))
    }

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
        route.get("/stocks", stocks::index);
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
