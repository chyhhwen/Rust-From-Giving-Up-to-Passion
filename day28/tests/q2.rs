//! Day 28 題 2：假的證交所
//!
//! 執行你的練習：cargo test --test q2
//! 參考解答：examples/q2.rs（cargo test --example q2）
//!
//! 測 prices:import，但不連網路。每個測試先用 client::fake() 決定「證交所」回什麼：
//!   1. 回下面的 CSV：指令成功，訊息是「已匯入 2026-12-02 的股價，結算了 1 筆委託」；
//!      只送出 1 個請求；daily_prices 有 2 列；多了 2302 山海電子；那筆買單成交。
//!   2. 回 500：指令失敗；一共送出 3 個請求（retry 3 次）；daily_prices 是空的。
//!   3. 回 200 但內容是維護頁：指令失敗，訊息有「股價檔裡沒有股票」；daily_prices 是空的。
//! 提示：client::fake().with(prices::SOURCE, 回應).prevent_stray_requests()，
//!       回應可以是字串，也可以是狀態碼（500）；http.assert_sent_count(n)；
//!       console 的成功訊息印在 stderr，用 assert_error_output_contains。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code, unused_mut)]

use app::actions::prices;
use app::models::{Order, OrderStatus, Stock};
use laravel::http::client;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

/// 假的證交所檔案：2026-12-02（民國 1151202）的兩支股票。練習用，公司和數字都是編的。
const CSV: &str = "\
日期,證券代號,證券名稱,成交股數,成交金額,開盤價,最高價,最低價,收盤價,漲跌價差,成交筆數
1151202,2301,小島半導體,25848000,25382736000,980,989,970,984,4,28720
1151202,2302,山海電子,8668000,1326204000,154.0,156.0,151.0,152.0,-4.0,9631
";

#[laravel::test]
async fn prices_are_downloaded_and_waiting_orders_settled(app: Application) -> laravel::Result<()> {
    // 一筆等 12-02 股價的買單：限價 975，最低 970，買得到。
    let stock = create!(Stock::factory() { code: "2301", name: "小島半導體" }).await?;
    let mut order = create!(Order::factory() {
        stock: &stock,
        price: Decimal::from(975),
        reserved: 976_389,
        trade_date: date(2026, 12, 2),
    })
    .await?;

    todo!();

    Ok(())
}

#[laravel::test]
async fn a_failing_exchange_is_tried_three_times_and_nothing_is_saved(app: Application) -> laravel::Result<()> {
    todo!();

    Ok(())
}

#[laravel::test]
async fn a_maintenance_page_is_not_saved_as_prices(app: Application) -> laravel::Result<()> {
    todo!();

    Ok(())
}
