use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::market;
use crate::models::{Holding, Order, Stock, User};

/// 一筆持股加上它現在的市值。`flatten` 讓模板可以直接寫 `position.quantity`。
#[derive(Serialize)]
struct Position {
    value: i64,
    #[serde(flatten)]
    holding: Holding,
}

/// 資產頁：現金、保留中的現金、持股市值和損益。（第 24 天）
/// `auth::page(home)`：已經登入的人打開登入、註冊頁時，帶他到這裡。
#[laravel::auth::page(home)]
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
            value: holding.value(),
            holding,
        })
        .collect();

    let orders = user
        .orders()
        .filter(Order::pending())
        .with(Order::stock)
        .order_by(Order::id.desc())
        .get()
        .await?;

    let cash = user.cash;
    let reserved: i64 = orders.iter().map(|order| order.reserved).sum();
    let value: i64 = holdings.iter().map(|position| position.value).sum();

    Ok(view(
        "dashboard",
        data! {
            cash,
            reserved,
            value,
            profit => cash + reserved + value - market::STARTING_CASH,
            holdings,
            orders,
        },
    ))
}
