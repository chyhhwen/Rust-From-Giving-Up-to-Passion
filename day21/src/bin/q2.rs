//! Day 21 題 2：只看自選股、成交量大的排前面
//!
//! 執行你的練習：cargo run --bin q2，打開 http://127.0.0.1:8000/stocks?watched=1（沒登入會先帶你去登入，登入完回到這頁）
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 題 1 的答案已經在下面了。今天換掉股票列表 stocks::index：
//!   1. 先查出自選股的 id：user.watched_stocks().query().pluck(Stock::id).await?。
//!   2. StockFilters 已經多了 watched。勾了「只看自選股」時加上 Stock::id.is_in(&watched)。
//!      .filter(filters.watched.then(|| …)) 傳 None 時不會加條件。
//!   3. 最近一天（prices::latest_date()）的成交量大的排前面：
//!      left_join("daily_prices", DailyPrice::stock_id.eq(Stock::id) & DailyPrice::date.eq(那一天))，
//!      再 order_by(DailyPrice::volume.desc())，最後才照代號排。
//!   4. data! 多傳 watched，模板才會顯示勾選框和 ★。
//! 提示：還沒匯入任何股價時 latest_date() 是 None，這時候就不要 join。
//!       直接開 /login 登入會出錯，原因在 README 的「常見錯誤」。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code)]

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
        // 題 2-1：自選股的 id
        let watched: Vec<i64> = todo!();

        // 題 2-2：勾了「只看自選股」時加條件
        let mut stocks = Stock::query()
            .filter(Stock::code.starts_with(&filters.q) | Stock::name.contains(&filters.q));

        // 題 2-3：最近一天成交量大的排前面

        let stocks = stocks
            .order_by(Stock::code)
            .with(Stock::latest_price)
            .paginate(50)
            .await?
            .with_query_string();

        // 題 2-4：多傳 watched
        Ok(view("stocks.index", data! { stocks, filters }))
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
