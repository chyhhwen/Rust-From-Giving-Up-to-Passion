//! Day 26 題 1 參考解答
//!
//! 執行：cargo run --example q1 -- prices:download

use std::process::ExitCode;

mod download {
    use app::actions::prices::{self, Quote};
    use app::market;
    use app::models::StockKind;
    use laravel::console::{Console, command};
    use laravel::http::client;
    use laravel::prelude::*;

    /// 證交所的上市個股日成交資訊，只有最近一個交易日。
    pub const SOURCE: &str = "https://www.twse.com.tw/exchangeReport/STOCK_DAY_ALL?response=open_data";

    /// 從證交所下載最新的收盤資料。
    pub async fn download() -> laravel::Result<String> {
        let response = client::get(SOURCE)
            // 最多等 30 秒；失敗了再試，一共 3 次，中間隔 1 秒。
            .timeout(30.seconds())
            .retry(3, 1.seconds())
            // 404、500 也算失敗，不要把錯誤頁當成股價。
            .ensure_successful()
            .await?;

        Ok(response.text().into_owned())
    }

    /// 下載證交所的檔案，看看裡面有什麼，不存進資料庫
    #[command("prices:download")]
    async fn show(console: &mut Console) -> laravel::Result<()> {
        let csv = download().await?;

        let mut rows = 0;
        let mut stocks = 0;
        let mut date = None;

        for quote in csv::Reader::from_reader(csv.as_bytes()).deserialize::<Quote>() {
            let quote = quote.context("股價檔的格式不對")?;

            rows += 1;
            date.get_or_insert(prices::parse_date(&quote.date)?);

            if StockKind::from_code(&quote.code).is_some() {
                stocks += 1;
            }
        }

        console.line(format!("下載了 {} 個位元組", market::format_twd(csv.len() as i64)));

        match date {
            Some(date) => console.success(format!("檔案裡是 {date} 的股價，共 {rows} 列，其中 {stocks} 支是我們交易的股票")),
            None => console.warn("檔案裡沒有股價"),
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
