//! Day 19 題 1 參考解答
//!
//! 執行：cargo run --example q1 -- cash:race ming@example.com 10000

use std::process::ExitCode;
use std::time::Duration;

use app::market::format_twd;
use app::models::User;
use laravel::console::{Console, command};
use laravel::db;
use laravel::task;

/// 同時保留兩筆現金，看看會不會花掉同一筆錢。最後會把保留的錢加回去。
#[command("cash:race")]
async fn race(
    /// 誰的帳號，例如 ming@example.com
    email: String,
    /// 每一筆保留多少元
    amount: i64,
    console: &mut Console,
) -> laravel::Result<()> {
    let user = User::query().filter(User::email.eq(&email)).first_or_fail().await?;

    console.line(format!(
        "{} 有 {} 元，同時保留兩筆 {} 元：",
        user.name,
        format_twd(user.cash),
        format_twd(amount)
    ));

    // 兩個獨立的 task，像兩個同時進來的請求。
    let first = task::spawn(reserve(user.id, amount));
    let second = task::spawn(reserve(user.id, amount));
    let results = [first.await??, second.await??];

    for (i, reserved) in results.iter().enumerate() {
        console.line(format!("第 {} 筆：{}", i + 1, if *reserved { "保留成功" } else { "現金不足" }));
    }

    let mut user = User::find_or_fail(user.id).await?;
    console.line(format!("現在剩 {} 元。", format_twd(user.cash)));

    // 練習用，把保留的錢加回去。
    let taken = amount * results.iter().filter(|reserved| **reserved).count() as i64;
    user.add_cash(taken).await?;

    Ok(())
}

/// 讀出使用者並鎖住這一列，直到 transaction 結束。
async fn lock(id: i64) -> laravel::Result<User> {
    User::query()
        .filter(User::id.eq(id))
        .lock_for_update()
        .first_or_fail()
        .await
}

/// 現金夠就扣掉 `amount`，回傳有沒有扣。
async fn reserve(user_id: i64, amount: i64) -> laravel::Result<bool> {
    db::transaction(async |_| {
        // 第二筆會停在這裡，等第一筆的 transaction 結束才讀得到使用者，讀到的就是扣過的現金。
        let mut user = lock(user_id).await?;

        if user.cash < amount {
            return Ok(false);
        }

        // 故意等一下，讓另一筆有機會插進來。真的網站裡，這段時間是在查資料、算費用。
        tokio::time::sleep(Duration::from_millis(500)).await;

        user.add_cash(-amount).await?;

        Ok(true)
    })
    .await
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
