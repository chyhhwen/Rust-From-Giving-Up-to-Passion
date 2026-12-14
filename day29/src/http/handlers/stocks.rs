use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::actions::prices;
use crate::models::{DailyPrice, Stock, User};

pub mod watch;

/// 股票列表的搜尋條件，從網址的 `?q=` 和 `?watched=` 來。只有股票代號和名稱，不是個資，可以放在網址。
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

/// 股票頁。多帶在不在自選股裡、手上的現金和這支股票可以賣幾股。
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
