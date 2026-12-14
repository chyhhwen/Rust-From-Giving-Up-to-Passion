use laravel::console::{Console, command};
use laravel::time::civil::Date;

use crate::actions::orders;

/// 用某一天的股價撮合等待中的委託
#[command("orders:settle")]
async fn settle_orders(
    /// 用哪一天的股價，例如 2026-12-15
    #[arg(long)]
    date: Date,
    console: &mut Console,
) -> laravel::Result<()> {
    let settled = orders::settle(date).await?;

    console.success(format!("用 {date} 的股價處理了 {settled} 筆委託"));

    Ok(())
}
