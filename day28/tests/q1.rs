//! Day 28 題 1：把時鐘撥到想要的時間
//!
//! 執行你的練習：cargo test --test q1
//! 參考解答：examples/q1.rs（cargo test --example q1）
//!
//! 這幾個函式都看「現在幾點」，測試要先把時鐘撥好，結果才會每次都一樣：
//!   1. 寫好 taipei()：台北時間的某年某月某日幾點幾分。寫好以後第一個測試就會過。
//!   2. 週五 9 點、週六中午、週日晚上 8 點下的委託，都是週一（12-07）成交。
//!   3. 每天 4 點以後才有當天的股價：週一 15:59 → 上週五（12-04），16:00 → 週一，
//!      週日晚上 → 上週五。
//!   4. are_due()：資料庫只有週五的股價，週一下午 5 點第一次問是 true，馬上再問是 false，
//!      過一小時又是 true；週一的股價進來、再過一小時，就是 false。
//! 提示：date(2026, 12, 2).at(8, 59, 0, 0) 沒有時區，要 .in_tz(market::TIMEZONE)?；
//!       app.travel_to(某一刻) 撥到那一刻，app.travel(1.hour()) 往後撥一小時。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code, unused_mut)]

use app::actions::prices;
use app::market;
use app::models::{DailyPrice, Order};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;
use laravel::time::civil::{date, time};

/// 台北時間的某一刻。
fn taipei(year: i16, month: i8, day: i8, hour: i8, minute: i8) -> laravel::Result<ZonedDateTime> {
    todo!()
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
    todo!();

    Ok(())
}

#[laravel::test]
async fn prices_are_expected_from_four_on_weekdays(app: Application) -> laravel::Result<()> {
    let four = time(16, 0, 0, 0);

    todo!();

    Ok(())
}

#[laravel::test]
async fn an_import_is_tried_once_an_hour_until_the_prices_are_new(app: Application) -> laravel::Result<()> {
    create!(DailyPrice::factory() { date: date(2026, 12, 4) }).await?;

    todo!();

    Ok(())
}
