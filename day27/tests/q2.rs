//! Day 27 題 2：結算的測試
//!
//! 執行你的練習：cargo test --test q2
//! 參考解答：examples/q2.rs（cargo test --example q2）
//!
//! 不經過網站，直接呼叫 orders::settle(TODAY)，再檢查資料庫。資料都準備好了，完成檢查的部分：
//!   1. 開盤 100、限價 103 的買單：成交，成交價 100.00，金額 100,000、手續費 142、證交稅 0，
//!      保留歸零；使用者拿回 103,146 - 100,142；多一筆 1,000 股、成本 100,142 的持股。
//!   2. 限價 94.9 的買單（最低 95，買不到）：結算兩次以後是失效，錢只退一次。
//! 提示：settle 改的是資料庫，先 order.refresh().await? 再看欄位；
//!       Holding::query().filter(Holding::user_id.eq(user.id)).first_or_fail()。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code, unused_mut)]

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
    todo!();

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

    todo!();

    Ok(())
}
