//! Day 13 題 1 參考解答
//!
//! 執行：cargo run --example q1 -- stocks:add 2302 山海電子
//!       cargo run --example q1 -- stocks:add 2302 山海電子工業

use std::process::ExitCode;

use app::models::{Stock, StockKind};
use laravel::console::{Console, command};
use laravel::model::{create, update};

/// 新增一支股票，已經有的話改名字
#[command("stocks:add")]
async fn add_stock(
    /// 代號，例如 2302
    code: String,
    /// 名稱，例如 山海電子
    name: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let Some(kind) = StockKind::from_code(&code) else {
        console.error(format!("{code} 不在我們交易的範圍"));
        return Ok(());
    };

    let existing = Stock::query().filter(Stock::code.eq(&code)).first().await?;

    match existing {
        Some(mut stock) => {
            let old = stock.name.clone();
            update!(stock { name: name }).await?;
            console.success(format!("{code} 改名：{old} → {}（id {}）", stock.name, stock.id));
        }
        None => {
            let stock = create!(Stock { code: code, name: name, kind: kind }).await?;
            console.success(format!("已新增 {} {}（id {}，{}）", stock.code, stock.name, stock.id, stock.created_at));
        }
    }

    Ok(())
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
