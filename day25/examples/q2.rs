//! Day 25 題 2 參考解答
//!
//! 執行：cargo run --example q2 -- schedule:list
//!       cargo run --example q2 -- schedule:run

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
        schedule
            .command("prices:import --file ../data/practice-5.csv")
            .every_minute()
            .when(are_due)
            .without_overlapping()
            // 練習用：排程預設把輸出丟掉，寫到檔案才看得到。
            .append_output_to("storage/logs/schedule.log");
    }

    /// 要不要匯入：資料庫裡最新的股價比應該已經公布的那天舊，而且一小時內沒試過。
    async fn are_due() -> laravel::Result<bool> {
        let expected = last_weekday_by(PUBLISHED_AT)?;
        let stored = prices::latest_date().await?;

        // `&&` 左邊是 false 就不會跑右邊，不用匯入的時候不會佔用這一小時。
        Ok(stored.is_none_or(|date| date < expected) && cache::add("prices:import-tried", true, 1.hour()).await?)
    }

    // 跟題 1 一樣。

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
