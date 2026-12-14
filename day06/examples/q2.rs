//! Day 6 題 2 參考解答
//!
//! 執行：cargo run --example q2

use laravel::time::civil::{Date, Time, time};
use laravel::time::{Dates, Timestamp};

const TIMEZONE: &str = "Asia/Taipei";

/// 開盤時間。開盤前的委託算當天，之後的算下一個交易日。
const OPENS_AT: Time = time(9, 0, 0, 0);

/// 在 `now` 這一刻送出的委託，要用哪一天的股價撮合。
fn next_trade_date(now: Timestamp) -> Date {
    let now = now.in_tz(TIMEZONE).expect("台北時區一定存在");
    let mut date = now.date();

    if now.time() >= OPENS_AT {
        date = date.tomorrow().expect("明天不會超出年份範圍");
    }

    while date.is_weekend() {
        date = date.tomorrow().expect("明天不會超出年份範圍");
    }

    date
}

/// `date` 這天台北開盤的那一刻。
fn opening(date: Date) -> Timestamp {
    date.to_datetime(OPENS_AT)
        .in_tz(TIMEZONE)
        .expect("台北時區一定存在")
        .timestamp()
}

fn main() {
    // 資料庫裡的時間都是 UTC（結尾的 Z）。台北比 UTC 快 8 小時。
    for text in [
        "2026-12-14T00:30:00Z", // 台北 12/14（一）08:30
        "2026-12-14T01:00:00Z", // 台北 12/14（一）09:00，剛開盤
        "2026-12-10T23:30:00Z", // 台北 12/11（五）07:30，UTC 還是 12/10
        "2026-12-11T06:00:00Z", // 台北 12/11（五）14:00
        "2026-12-12T02:00:00Z", // 台北 12/12（六）10:00
    ] {
        let now: Timestamp = text.parse().unwrap();
        let date = next_trade_date(now);
        let taipei = now.in_tz(TIMEZONE).unwrap();

        println!(
            "UTC {now} = 台北 {} {:?} → 交易日 {date}，開盤是 UTC {}",
            taipei.format("%m-%d %H:%M"),
            taipei.weekday(),
            opening(date),
        );
    }
}
