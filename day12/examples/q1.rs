//! Day 12 題 1 參考解答
//!
//! 先建立資料表：cargo run --example q1 -- migrate
//! 執行：cargo run --example q1 -- stocks:add 2301 小島半導體

use std::process::ExitCode;

use app::models::StockKind;
use laravel::console::{Console, command};
use laravel::db::{self, values};

/// 新增一支股票
#[command("stocks:add")]
async fn add_stock(
    /// 代號，例如 2301
    code: String,
    /// 名稱，例如 小島半導體
    name: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let Some(kind) = StockKind::from_code(&code) else {
        console.error(format!("{code} 不在我們交易的範圍"));
        return Ok(());
    };

    let now = laravel::now().timestamp();

    db::table("stocks")
        .insert(values! {
            code: &code,
            name: &name,
            kind: kind,
            created_at: now,
            updated_at: now,
        })
        .await?;

    console.success(format!("已新增 {code} {name}（{kind:?}）"));

    Ok(())
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            // 讓 Laravel 也在這個檔案裡找 #[command]。src/ 裡的指令不用這行就找得到。
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
