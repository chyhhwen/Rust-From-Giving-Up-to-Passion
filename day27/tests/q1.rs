//! Day 27 題 1：網站的測試
//!
//! 執行你的練習：cargo test --test q1
//! 參考解答：examples/q1.rs（cargo test --example q1）
//!
//! 第一個測試寫好了，照著它完成另外三個。每個測試都有自己的空資料庫。
//!   1. 註冊：送出表單以後被帶到資產頁、已經登入，users 表有這個人，現金 1,000,000。
//!   2. 沒登入打開 /dashboard、/stocks、/orders，都被帶到登入頁。
//!   3. 資產頁：資料準備好了，用 acting_as 登入後檢查 cash、reserved、value、profit 四個數字。
//! 提示：.assert_redirect_to(route!(dashboard::show)?)、.assert_authenticated()、
//!       app.assert_database_has("users", json!({ ... }))、.assert_view_has("cash", 800_000)。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code, unused_mut)]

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
    let response = app
        .post("/register")
        .form([
            ("name", "小明"),
            ("email", "Ming@Example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await;

    // 被帶到資產頁、已經登入；電子郵件存成小寫（第 17 天），現金是預設的 100 萬。
    todo!();

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_log_in(app: Application) -> laravel::Result<()> {
    todo!();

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

    // 800,000 + 100,142 + 102,000 - 1,000,000
    todo!();

    Ok(())
}
