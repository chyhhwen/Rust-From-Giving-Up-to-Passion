use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::{DailyPrice, Stock, User};

/// 股票列表的搜尋條件，從網址的 `?q=` 來。只有股票代號和名稱，不是個資，可以放在網址。
#[laravel::query]
#[derive(Serialize)]
pub struct StockFilters {
    #[default]
    #[validate(max_length(50))]
    q: String,
}

pub async fn index(Query(filters): Query<StockFilters>) -> laravel::Result<View> {
    let stocks = Stock::query()
        .filter(Stock::code.starts_with(&filters.q) | Stock::name.contains(&filters.q))
        .order_by(Stock::code)
        .with(Stock::latest_price)
        .paginate(50)
        .await?
        .with_query_string();

    Ok(view("stocks.index", data! { stocks, filters }))
}

/// 股票頁。多帶手上的現金和這支股票可以賣幾股給下單表單。
pub async fn show(user: Authenticated<User>, stock: Stock) -> laravel::Result<View> {
    let prices = stock
        .prices()
        .order_by(DailyPrice::date.desc())
        .limit(20)
        .get()
        .await?;

    let sellable = user.sellable(&stock).await?;

    Ok(view(
        "stocks.show",
        data! { stock, prices, sellable, cash => user.cash },
    ))
}
