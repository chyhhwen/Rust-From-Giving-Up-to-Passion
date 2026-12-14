//! Day 19 題 1：兩筆同時來，錢會不會被花兩次
//!
//! 執行你的練習：cargo run --bin q1 -- cash:race ming@example.com 10000
//! 參考解答：examples/q1.rs（cargo run --example q1 -- cash:race ming@example.com 10000）
//!
//! cash:race 會同時保留兩筆現金。金額選一個「一筆夠、兩筆不夠」的數字，例如你的現金是 12,794 元就用 10000。
//! 先照原樣跑一次，看看兩筆是不是都成功了、現金是不是變成負的（最後會把錢加回去）。然後：
//!   1. 寫 lock(id)：User::query().filter(User::id.eq(id)).lock_for_update().first_or_fail()。
//!   2. reserve 整段包進 db::transaction(async |_| { ... }).await，
//!      第一行改成 let mut user = lock(user_id).await?;
//! 再跑一次，應該一筆成功、一筆「現金不足」。
//! 提示：lock_for_update 要在 transaction 裡才有用，transaction 一結束就放開。只有 transaction、沒有鎖也不行，兩個都試試看。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code)]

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
    // 題 1-1
    todo!()
}

/// 現金夠就扣掉 `amount`，回傳有沒有扣。
async fn reserve(user_id: i64, amount: i64) -> laravel::Result<bool> {
    // 題 1-2：包進 db::transaction，用 lock 讀使用者。
    let mut user = User::find_or_fail(user_id).await?;

    if user.cash < amount {
        return Ok(false);
    }

    // 故意等一下，讓另一筆有機會插進來。真的網站裡，這段時間是在查資料、算費用。
    tokio::time::sleep(Duration::from_millis(500)).await;

    user.add_cash(-amount).await?;

    Ok(true)
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
