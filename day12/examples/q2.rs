//! Day 12 題 2 參考解答
//!
//! 執行：cargo run --example q2 -- stocks:list
//!       cargo run --example q2 -- stocks:list --etf

use std::process::ExitCode;

use app::models::StockKind;
use laravel::console::{Console, command};
use laravel::db::{self, col};

/// stocks 表的一列，只拿我們要的欄位。
#[derive(db::FromRow)]
struct StockRow {
    code: String,
    name: String,
    kind: StockKind,
}

/// 列出資料庫裡的股票
#[command("stocks:list")]
async fn list_stocks(
    /// 只列出 ETF
    #[arg(long)]
    etf: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let mut query = db::table("stocks").select(["code", "name", "kind"]).order_by(col("code").asc());

    if etf {
        query = query.filter(col("kind").eq(StockKind::Etf));
    }

    let stocks: Vec<StockRow> = query.get().await?;

    for stock in &stocks {
        console.line(format!("{} {}（{:?}）", stock.code, stock.name, stock.kind));
    }

    console.info(format!("共 {} 支", stocks.len()));

    Ok(())
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
