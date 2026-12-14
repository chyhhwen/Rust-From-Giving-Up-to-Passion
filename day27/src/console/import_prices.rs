use std::path::PathBuf;

use laravel::console::{Console, command};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::{orders, prices};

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
    let csv = match &file {
        Some(path) => tokio::fs::read_to_string(path)
            .await
            .with_context(|| format!("讀不到 {}", path.display()))?,
        None => prices::download().await?,
    };

    let date = prices::import(&csv, date).await?;
    let settled = orders::settle(date).await?;

    console.success(format!("已匯入 {date} 的股價，結算了 {settled} 筆委託"));

    Ok(())
}
