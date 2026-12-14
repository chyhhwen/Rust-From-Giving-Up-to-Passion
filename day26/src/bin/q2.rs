//! Day 26 題 2：沒給檔案就下載
//!
//! 執行你的練習：cargo run --bin q2 -- prices:import
//!               cargo run --bin q2 -- prices:import --file ../data/practice-5.csv
//!               cargo run --bin q2 -- schedule:run
//! 參考解答：examples/q2.rs（cargo run --example q2 -- prices:import）
//!
//! 這個 prices:import 會蓋掉 src/ 裡的那個，--file 變成可以不給。完成兩個地方：
//!   1. import_prices 的 csv：有給 file 就讀檔案（跟 src/ 一樣），沒給就呼叫 download()。
//!   2. schedule：第 25 天的排程，拿掉 --file。
//! 提示：file 是 Option<PathBuf>，用 match &file；download 已經從題 1 搬過來了。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code, unused_mut)]

use std::process::ExitCode;

mod import {
    use std::path::PathBuf;

    use app::actions::{orders, prices};
    use laravel::console::{Console, command};
    use laravel::http::client;
    use laravel::prelude::*;
    use laravel::schedule::{self, Schedule};
    use laravel::time::civil::Date;

    /// 證交所的上市個股日成交資訊，只有最近一個交易日。
    pub const SOURCE: &str = "https://www.twse.com.tw/exchangeReport/STOCK_DAY_ALL?response=open_data";

    /// 從證交所下載最新的收盤資料。（題 1）
    pub async fn download() -> laravel::Result<String> {
        let response = client::get(SOURCE)
            .timeout(30.seconds())
            .retry(3, 1.seconds())
            .ensure_successful()
            .await?;

        Ok(response.text().into_owned())
    }

    /// 匯入最新的收盤價，並撮合等這天股價的委託
    #[command("prices:import")]
    async fn import_prices(
        /// 改讀這個 CSV 檔，不從證交所下載
        #[arg(long)]
        file: Option<PathBuf>,
        /// 練習用：把股價當成這一天的（例如 2026-12-15），用來撮合交易日在這天的委託
        #[arg(long)]
        date: Option<Date>,
        console: &mut Console,
    ) -> laravel::Result<()> {
        // 有給檔案就讀檔案，沒給就下載。
        let csv: String = todo!();

        let date = prices::import(&csv, date).await?;
        let settled = orders::settle(date).await?;

        console.success(format!("已匯入 {date} 的股價，結算了 {settled} 筆委託"));

        Ok(())
    }

    #[schedule::tasks]
    fn schedule(schedule: &mut Schedule) {
        // 第 25 天的排程，拿掉 --file：真的去證交所下載。
        todo!()
    }
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
