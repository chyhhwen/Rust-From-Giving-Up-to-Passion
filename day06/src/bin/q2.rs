//! Day 6 題 2：委託算哪一天
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 1. next_trade_date(now)：在 now 這一刻送出的委託，要用哪一天的股價撮合。
//!    先把 now 換成台北時間；台北 9:00 以前算今天，9:00（含）以後算明天；
//!    遇到週六、週日就再往後一天。（國定假日先不管，README 有說明。）
//! 2. opening(date)：date 這天台北 9:00 是哪一刻（Timestamp）。
//! 提示：
//!   now.in_tz(TIMEZONE) 回傳 Result<ZonedDateTime>，台北時區一定存在，可以 .expect(...)。
//!   ZonedDateTime 有 .date() 和 .time()；Date 有 .tomorrow()（回傳 Result）。
//!   is_weekend() 來自 laravel::time::Dates，所以上面要 use 它。
//!   date.to_datetime(OPENS_AT) 得到「沒有時區的日期時間」，再 .in_tz(TIMEZONE)?.timestamp()。

#![allow(unused_variables, dead_code, unused_imports)]

use laravel::time::civil::{Date, Time, time};
use laravel::time::{Dates, Timestamp};

const TIMEZONE: &str = "Asia/Taipei";

/// 開盤時間。開盤前的委託算當天，之後的算下一個交易日。
const OPENS_AT: Time = time(9, 0, 0, 0);

/// 在 `now` 這一刻送出的委託，要用哪一天的股價撮合。
fn next_trade_date(now: Timestamp) -> Date {
    todo!("題 2：委託算哪一天")
}

/// `date` 這天台北開盤的那一刻。
fn opening(date: Date) -> Timestamp {
    todo!("題 2：開盤的那一刻")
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
