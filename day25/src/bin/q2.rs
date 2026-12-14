//! Day 25 題 2：排程
//!
//! 執行你的練習：cargo run --bin q2 -- schedule:list
//!               cargo run --bin q2 -- schedule:run
//! 參考解答：examples/q2.rs（cargo run --example q2 -- schedule:run）
//!
//! 先照 README 準備：.env 加 CACHE_STORE=database，跑 migrate，建 storage/logs 資料夾。
//! 完成兩個地方：
//!   1. schedule：排 "prices:import --file ../data/practice-5.csv"，每分鐘一次，
//!      are_due 是 true 才跑，上一次還沒跑完就不要再跑，輸出接到 storage/logs/schedule.log。
//!   2. are_due：題 1 的條件，再加上一小時內沒試過，用 cache::add("prices:import-tried", true, 1.hour())。
//! 提示：.when(are_due) 傳函式本身，不要加 ()；
//!       把 cache::add 放在 && 的右邊，不用匯入的時候才不會佔掉這一小時。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code, unused_mut)]

use std::process::ExitCode;

mod tasks {
    use app::actions::prices;
    use app::market;
    use laravel::cache;
    use laravel::prelude::*;
    use laravel::schedule::{self, Schedule};
    use laravel::time::Dates;
    use laravel::time::civil::{Date, Time, time};

    /// 這個時間以後，證交所通常已經公布當天的檔案。
    const PUBLISHED_AT: Time = time(16, 0, 0, 0);

    #[schedule::tasks]
    fn schedule(schedule: &mut Schedule) {
        // 每分鐘檢查一次，網站晚開也能馬上補上錯過的那天。
        // 明天才會從證交所下載，今天先讀練習用的檔案。
        todo!()
    }

    /// 要不要匯入：資料庫裡最新的股價比應該已經公布的那天舊，而且一小時內沒試過。
    async fn are_due() -> laravel::Result<bool> {
        let expected = last_weekday_by(PUBLISHED_AT)?;
        let stored = prices::latest_date().await?;

        todo!()
    }

    // 跟題 1 一樣，寫好了。

    fn last_weekday_by(time: Time) -> laravel::Result<Date> {
        let now = laravel::now().in_tz(market::TIMEZONE)?;
        let mut date = now.date();

        if now.time() < time {
            date = date.yesterday()?;
        }

        while date.is_weekend() {
            date = date.yesterday()?;
        }

        Ok(date)
    }
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
