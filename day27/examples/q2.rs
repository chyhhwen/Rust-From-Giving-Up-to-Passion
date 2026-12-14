//! Day 27 題 2 參考解答
//!
//! 執行：cargo test --example q2

// 這個檔案只有測試：不是用 cargo test 編譯時，下面用到的東西看起來都沒用到。
#![cfg_attr(not(test), allow(unused_imports, dead_code))]

use app::actions::orders;
use app::models::{DailyPrice, Holding, Order, OrderStatus, Stock, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};

/// 測試裡的「今天」。寫死一個日期，不管哪天跑結果都一樣。
const TODAY: Date = date(2026, 12, 2);

fn decimal(text: &str) -> Decimal {
    text.parse().unwrap()
}

/// 開 100、最高 105、最低 95、收 102 的一支股票。
async fn traded_stock() -> laravel::Result<Stock> {
    let stock = Stock::factory().create().await?;
    create!(DailyPrice::factory() { stock: &stock, date: TODAY }).await?;

    Ok(stock)
}

#[laravel::test]
async fn a_buy_order_fills_at_the_open_when_that_is_cheaper_than_the_limit(_app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { cash: 0 }).await?;
    let stock = traded_stock().await?;
    let mut order = create!(Order::factory() {
        user: &user,
        stock: &stock,
        price: decimal("103"),
        reserved: 103_146,
        trade_date: TODAY,
    })
    .await?;

    orders::settle(TODAY).await?;

    // 開盤 100 比限價 103 便宜，用 100 成交：100,000 元加手續費 142。
    order.refresh().await?;
    assert_eq!(order.status, OrderStatus::Filled);
    assert_eq!(order.filled_price, Some(decimal("100.00")));
    assert_eq!((order.amount, order.fee, order.tax), (100_000, 142, 0));
    assert_eq!(order.reserved, 0);

    // 多保留的錢退回來。
    user.refresh().await?;
    assert_eq!(user.cash, 103_146 - 100_142);

    let holding = Holding::query()
        .filter(Holding::user_id.eq(user.id))
        .first_or_fail()
        .await?;
    assert_eq!((holding.stock_id, holding.quantity, holding.cost), (stock.id, 1_000, 100_142));

    Ok(())
}

#[laravel::test]
async fn an_order_the_price_never_reached_expires_and_returns_its_cash(_app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { cash: 5_000 }).await?;
    let stock = traded_stock().await?;
    // 最低 95，限價 94.9 買不到。
    let mut order = create!(Order::factory() {
        user: &user,
        stock: &stock,
        price: decimal("94.9"),
        reserved: 95_035,
        trade_date: TODAY,
    })
    .await?;

    // 跑兩次：第二次不能再退一次錢。
    orders::settle(TODAY).await?;
    orders::settle(TODAY).await?;

    order.refresh().await?;
    user.refresh().await?;
    assert_eq!(order.status, OrderStatus::Expired);
    assert_eq!(user.cash, 5_000 + 95_035);

    Ok(())
}

fn main() {}
