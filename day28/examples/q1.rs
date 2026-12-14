//! Day 28 題 1 參考解答
//!
//! 執行：cargo test --example q1

// 這個檔案只有測試：不是用 cargo test 編譯時，下面用到的東西看起來都沒用到。
#![cfg_attr(not(test), allow(unused_imports, dead_code))]

use app::actions::prices;
use app::market;
use app::models::{DailyPrice, Order};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;
use laravel::time::civil::{date, time};

/// 台北時間的某一刻。
fn taipei(year: i16, month: i8, day: i8, hour: i8, minute: i8) -> laravel::Result<ZonedDateTime> {
    Ok(date(year, month, day).at(hour, minute, 0, 0).in_tz(market::TIMEZONE)?)
}

#[laravel::test]
async fn orders_placed_before_nine_trade_the_same_day(app: Application) -> laravel::Result<()> {
    // 2026-12-02 是週三。
    app.travel_to(taipei(2026, 12, 2, 8, 59)?);
    assert_eq!(Order::next_trade_date()?, date(2026, 12, 2));

    app.travel_to(taipei(2026, 12, 2, 9, 0)?);
    assert_eq!(Order::next_trade_date()?, date(2026, 12, 3));

    Ok(())
}

#[laravel::test]
async fn orders_placed_on_friday_or_the_weekend_trade_on_monday(app: Application) -> laravel::Result<()> {
    for (day, hour) in [(4, 9), (5, 12), (6, 20)] {
        app.travel_to(taipei(2026, 12, day, hour, 0)?);
        assert_eq!(Order::next_trade_date()?, date(2026, 12, 7), "12 月 {day} 日 {hour} 點");
    }

    Ok(())
}

#[laravel::test]
async fn prices_are_expected_from_four_on_weekdays(app: Application) -> laravel::Result<()> {
    let four = time(16, 0, 0, 0);

    // 週一 15:59 還在等，應該要有的是上週五的。
    app.travel_to(taipei(2026, 12, 7, 15, 59)?);
    assert_eq!(market::last_weekday_by(four)?, date(2026, 12, 4));

    app.travel_to(taipei(2026, 12, 7, 16, 0)?);
    assert_eq!(market::last_weekday_by(four)?, date(2026, 12, 7));

    // 週日晚上還是週五的。
    app.travel_to(taipei(2026, 12, 6, 20, 0)?);
    assert_eq!(market::last_weekday_by(four)?, date(2026, 12, 4));

    Ok(())
}

#[laravel::test]
async fn an_import_is_tried_once_an_hour_until_the_prices_are_new(app: Application) -> laravel::Result<()> {
    create!(DailyPrice::factory() { date: date(2026, 12, 4) }).await?;

    // 週一下午 5 點：資料庫只有週五的，該匯入了。試過一次，一小時內不再試。
    app.travel_to(taipei(2026, 12, 7, 17, 0)?);
    assert!(prices::are_due().await?);
    assert!(!prices::are_due().await?);

    // 一小時後再試一次。
    app.travel(1.hour());
    assert!(prices::are_due().await?);

    // 週一的股價進來以後，就不用了。
    create!(DailyPrice::factory() { date: date(2026, 12, 7) }).await?;
    app.travel(1.hour());
    assert!(!prices::are_due().await?);

    Ok(())
}

fn main() {}
