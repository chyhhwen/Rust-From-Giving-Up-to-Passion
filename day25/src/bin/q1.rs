//! Day 25 題 1：什麼時候該匯入
//!
//! 執行你的練習：cargo run --bin q1 -- prices:due
//! 參考解答：examples/q1.rs（cargo run --example q1 -- prices:due）
//!
//! prices:due 會印出現在、應該有的股價和資料庫裡最新的股價。完成兩個地方：
//!   1. last_weekday_by：台北時間的今天，還沒到 `time` 就從昨天算，遇到週末往前找。
//!   2. due 裡的 is_due：沒有股價，或最新的比應該有的舊。
//! 提示：跟第 18 天的 next_trade_date 反過來，tomorrow 換成 yesterday；Option 有 is_none_or。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code, unused_mut)]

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
        todo!()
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
        let is_due: bool = todo!();

        if is_due {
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
