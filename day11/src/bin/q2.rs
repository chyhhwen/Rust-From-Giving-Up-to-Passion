//! Day 11 題 2：自己的過濾器
//!
//! 執行你的練習：cargo run --bin q2，然後打開 http://127.0.0.1:8000/dates
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 模板 resources/views/dates.html 用 {{ today|minguo }} 顯示民國年，但 minguo 這個過濾器還不存在。
//! 1. 寫 minguo：把 "2026-12-02" 這樣的文字變成 "115/12/02"。讀不懂就原樣回傳。
//! 2. 在 main 裡用 with_views 把它登記成名叫 "minguo" 的過濾器（app.rs 登記 twd 的寫法可以參考）。
//! 提示：日期交給模板時會變成文字，所以過濾器收到的是 String；text.parse::<Date>() 可以轉回來。
//!       with_views 可以呼叫好幾次，app.rs 登記的 twd 還在。

#![allow(unused_variables, unused_imports, dead_code)]

use std::process::ExitCode;

use app::market;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::view::View;

/// 模板的過濾器：`2026-12-02` → `115/12/02`。讀不懂的文字原樣顯示。
fn minguo(text: String) -> String {
    todo!("題 2：民國年的過濾器")
}

async fn show() -> laravel::Result<View> {
    let dates: Vec<Date> = ["2026-12-01", "2026-12-02", "2026-12-03", "2026-12-04", "2026-12-07"]
        .into_iter()
        .map(|text| text.parse())
        .collect::<Result<_, _>>()?;

    Ok(view(
        "dates",
        data! { today => market::today()?, dates, starting_cash => market::STARTING_CASH },
    ))
}

fn routes(route: &mut Router) {
    route.get("/dates", show);
}

fn main() -> ExitCode {
    app::configure()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        // 題 2：在這裡用 with_views 登記 minguo
        .run()
}
