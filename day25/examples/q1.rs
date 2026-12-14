//! Day 25 題 1 參考解答
//!
//! 執行：cargo run --example q1 -- prices:due

use std::process::ExitCode;

mod due {
    use app::actions::prices;
    use app::market;
    use laravel::console::{Console, command};
    use laravel::time::Dates;
    use laravel::time::civil::{Date, Time, time};

    /// 這個時間以後，證交所通常已經公布當天的檔案。
    const PUBLISHED_AT: Time = time(16, 0, 0, 0);

    /// 台北時間已經過了 `time` 的最近一個平日，例如收盤資料應該已經公布的那天。
    fn last_weekday_by(time: Time) -> laravel::Result<Date> {
        let now = laravel::now().in_tz(market::TIMEZONE)?;
        let mut date = now.date();

        // 還沒到 `time`，今天的還沒出來，從昨天開始找。
        if now.time() < time {
            date = date.yesterday()?;
        }

        // 週末沒有開盤，往前找到週五。
        while date.is_weekend() {
            date = date.yesterday()?;
        }

        Ok(date)
    }


    fn weekday(date: Date) -> &'static str {
        ["一", "二", "三", "四", "五", "六", "日"][date.weekday().to_monday_zero_offset() as usize]
    }

    /// 看看現在該不該匯入股價
    #[command("prices:due")]
    async fn due(console: &mut Console) -> laravel::Result<()> {
        let now = laravel::now().in_tz(market::TIMEZONE)?;
        let expected = last_weekday_by(PUBLISHED_AT)?;
        // 第 21 天用過的：daily_prices 裡最新的日期，一筆都沒有時是 `None`。
        let stored = prices::latest_date().await?;

        console.line(format!("台北現在：{}（週{}）", now.format("%Y-%m-%d %H:%M"), weekday(now.date())));
        console.line(format!("證交所應該已經公布：{expected}（週{}）的股價", weekday(expected)));

        match stored {
            Some(date) => console.line(format!("資料庫最新的股價：{date}")),
            None => console.line("資料庫裡還沒有股價"),
        }

        // 沒有股價，或最新的比應該有的舊，就該匯入了。
        if stored.is_none_or(|date| date < expected) {
            console.warn("該匯入了。");
        } else {
            console.success("不用匯入。");
        }

        Ok(())
    }
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
