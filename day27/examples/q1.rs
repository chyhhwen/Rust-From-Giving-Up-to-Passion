//! Day 27 題 1 參考解答
//!
//! 執行：cargo test --example q1

// 這個檔案只有測試：不是用 cargo test 編譯時，下面用到的東西看起來都沒用到。
#![cfg_attr(not(test), allow(unused_imports, dead_code))]

use app::http::handlers::{dashboard, sessions};
use app::models::{DailyPrice, Holding, Order, Stock, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok().assert_see("迷你交易系統");
}

#[laravel::test]
async fn people_can_register_and_start_with_a_million(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "小明"),
            ("email", "Ming@Example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated();

    // 電子郵件存成小寫（第 17 天的 #[transform(lowercase)]），現金是預設的 100 萬。
    app.assert_database_has("users", json!({ "email": "ming@example.com", "cash": 1_000_000 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_log_in(app: Application) -> laravel::Result<()> {
    for uri in ["/dashboard", "/stocks", "/orders"] {
        app.get(uri)
            .await
            .assert_redirect_to(route!(sessions::create)?);
    }

    Ok(())
}

#[laravel::test]
async fn the_dashboard_adds_up_cash_orders_and_holdings(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { cash: 800_000 }).await?;
    let stock = Stock::factory().create().await?;
    // 收盤 102：1,000 股值 102,000。
    create!(DailyPrice::factory() { stock: &stock }).await?;
    create!(Holding::factory() { user: &user, stock: &stock, quantity: 1_000, cost: 100_142 }).await?;
    create!(Order::factory() { user: &user, reserved: 100_142 }).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_view_has("cash", 800_000)
        .assert_view_has("reserved", 100_142)
        .assert_view_has("value", 102_000)
        // 800,000 + 100,142 + 102,000 - 1,000,000
        .assert_view_has("profit", 2_142)
        .assert_see("800,000");

    Ok(())
}

fn main() {}
