//! Day 28 題 2 參考解答
//!
//! 執行：cargo test --example q2

// 這個檔案只有測試：不是用 cargo test 編譯時，下面用到的東西看起來都沒用到。
#![cfg_attr(not(test), allow(unused_imports, dead_code))]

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
    // 不連網路：打到證交所的請求，回上面那個檔案；其他網址一律當成錯誤。
    let http = client::fake().with(prices::SOURCE, CSV).prevent_stray_requests();

    // 一筆等 12-02 股價的買單：限價 975，最低 970，買得到。
    let stock = create!(Stock::factory() { code: "2301", name: "小島半導體" }).await?;
    let mut order = create!(Order::factory() {
        stock: &stock,
        price: Decimal::from(975),
        reserved: 976_389,
        trade_date: date(2026, 12, 2),
    })
    .await?;

    app.command("prices:import")
        .await
        .assert_successful()
        .assert_error_output_contains("已匯入 2026-12-02 的股價，結算了 1 筆委託");

    http.assert_sent_count(1);
    app.assert_database_count("daily_prices", 2).await;
    app.assert_database_has("stocks", json!({ "code": "2302", "name": "山海電子" })).await;

    order.refresh().await?;
    assert_eq!(order.status, OrderStatus::Filled);

    Ok(())
}

#[laravel::test]
async fn a_failing_exchange_is_tried_three_times_and_nothing_is_saved(app: Application) -> laravel::Result<()> {
    let http = client::fake().with(prices::SOURCE, 500).prevent_stray_requests();

    app.command("prices:import").await.assert_failed();

    // retry(3, ...)：一共 3 次。假的請求不會真的等 1 秒。
    http.assert_sent_count(3);
    app.assert_database_empty("daily_prices").await;

    Ok(())
}

#[laravel::test]
async fn a_maintenance_page_is_not_saved_as_prices(app: Application) -> laravel::Result<()> {
    // 回 200，內容卻不是股價。
    let _http = client::fake()
        .with(prices::SOURCE, "<html><body>系統維護中</body></html>")
        .prevent_stray_requests();

    app.command("prices:import")
        .await
        .assert_failed()
        .assert_error_output_contains("股價檔裡沒有股票");

    app.assert_database_empty("daily_prices").await;

    Ok(())
}

fn main() {}
