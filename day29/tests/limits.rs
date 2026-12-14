//! 第 29 天：漲跌停。
//!
//! 練習時改 src/models/stock.rs 和 src/http/handlers/orders.rs，讓這個檔案的測試都通過：
//! cargo test --test limits

use app::models::{DailyPrice, Stock, StockKind, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;
use laravel::time::civil::date;

fn decimal(text: &str) -> Decimal {
    text.parse().unwrap()
}

fn form(stock: &Stock, side: &str, price: &str, quantity: &str) -> [(&'static str, String); 4] {
    [
        ("stock_id", stock.id.to_string()),
        ("side", side.to_owned()),
        ("price", price.to_owned()),
        ("quantity", quantity.to_owned()),
    ]
}

/// 2026-12-02（週三）早上 8 點：委託的交易日是 12-02，前一天是 12-01。
fn wednesday_morning() -> laravel::Result<ZonedDateTime> {
    Ok(date(2026, 12, 2).at(8, 0, 0, 0).in_tz("Asia/Taipei")?)
}

/// 12-01 收在 `close` 的一支普通股。
async fn stock_that_closed_at(close: &str) -> laravel::Result<Stock> {
    let stock = Stock::factory().create().await?;
    create!(DailyPrice::factory() { stock: &stock, date: date(2026, 12, 1), close: decimal(close) }).await?;

    Ok(stock)
}

#[test]
fn limits_are_ten_percent_rounded_into_the_ticks() {
    for (kind, close, up, down) in [
        // 第 14 天的 2603：54.67 往下到 54.60，44.73 往上到 44.75。
        (StockKind::Common, "49.70", "54.60", "44.75"),
        // 6201：鎖跌停在 7.95。
        (StockKind::Common, "8.83", "9.71", "7.95"),
        // 跨過 100 元：漲停那邊一格變成 0.5 元，跌停那邊還是 0.1 元。
        (StockKind::Common, "111.00", "122.00", "99.90"),
        // 1,000 元以上一格 5 元。
        (StockKind::Common, "989.00", "1085.00", "891.00"),
        // ETF 50 元以上一格 0.05 元。
        (StockKind::Etf, "62.80", "69.05", "56.55"),
        // 剛好在格子上就不動。
        (StockKind::Common, "102.00", "112.00", "91.80"),
    ] {
        let close = decimal(close);

        assert_eq!(kind.limit_up(&close).to_string(), up, "{close} 的漲停");
        assert_eq!(kind.limit_down(&close).to_string(), down, "{close} 的跌停");
    }
}

#[laravel::test]
async fn orders_above_the_limit_up_are_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = stock_that_closed_at("49.70").await?;
    app.travel_to(wednesday_morning()?);

    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "buy", "54.70", "1000"))
        .await
        .assert_invalid_messages(&[("price", "漲停價是 54.60 元，價格不能更高。")]);

    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "buy", "54.60", "1000"))
        .await
        .assert_valid(&["price", "quantity"]);

    app.assert_database_count("orders", 1).await;

    Ok(())
}

#[laravel::test]
async fn orders_below_the_limit_down_are_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = stock_that_closed_at("8.83").await?;
    app.travel_to(wednesday_morning()?);

    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "buy", "7.94", "1000"))
        .await
        .assert_invalid_messages(&[("price", "跌停價是 7.95 元，價格不能更低。")]);

    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "buy", "7.95", "1000"))
        .await
        .assert_valid(&["price", "quantity"]);

    app.assert_database_count("orders", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_preview_checks_the_limits_too(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = stock_that_closed_at("49.70").await?;
    app.travel_to(wednesday_morning()?);

    app.post("/order-previews")
        .acting_as(&user)
        .form(form(&stock, "buy", "54.70", "1000"))
        .await
        .assert_invalid_messages(&[("price", "漲停價是 54.60 元")]);

    Ok(())
}

#[laravel::test]
async fn the_limits_come_from_the_day_before_the_trade_date(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = stock_that_closed_at("49.70").await?;
    // 12-02 收 54.60，所以 12-03 的漲停是 60.00。
    create!(DailyPrice::factory() { stock: &stock, date: date(2026, 12, 2), close: decimal("54.60") }).await?;

    // 12-02 早上 8 點下的單在 12-02 交易，看的是 12-01 的 49.70。
    app.travel_to(wednesday_morning()?);
    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "buy", "55.00", "1000"))
        .await
        .assert_invalid(&["price"]);

    // 12-02 晚上 8 點下的單在 12-03 交易，看的是 12-02 的 54.60。
    app.travel_to(date(2026, 12, 2).at(20, 0, 0, 0).in_tz("Asia/Taipei")?);
    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "buy", "55.00", "1000"))
        .await
        .assert_valid(&["price", "quantity"]);

    app.assert_database_count("orders", 1).await;

    Ok(())
}

#[laravel::test]
async fn stocks_without_prices_are_not_checked(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stock = Stock::factory().create().await?;
    app.travel_to(wednesday_morning()?);

    app.post("/orders")
        .acting_as(&user)
        .form(form(&stock, "buy", "500", "1000"))
        .await
        .assert_valid(&["price", "quantity"]);

    app.assert_database_count("orders", 1).await;

    Ok(())
}
