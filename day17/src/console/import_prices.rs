use std::path::PathBuf;

use laravel::console::{Console, command};
use laravel::prelude::*;

use crate::actions::prices;

/// 匯入一個股價檔
#[command("prices:import")]
async fn import_prices(
    /// 股價檔，例如 ../data/practice-1.csv
    #[arg(long)]
    file: PathBuf,
    console: &mut Console,
) -> laravel::Result<()> {
    let csv = tokio::fs::read_to_string(&file)
        .await
        .with_context(|| format!("讀不到 {}", file.display()))?;

    let date = prices::import(&csv).await?;

    console.success(format!("已匯入 {date} 的股價"));

    Ok(())
}
