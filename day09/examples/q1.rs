//! Day 9 題 1 參考解答
//!
//! 執行：cargo run --example q1（不加參數就是啟動網站，按 Ctrl+C 停止）
//! 看路由：cargo run --example q1 -- route:list

use std::process::ExitCode;

use laravel::prelude::*;

/// 跟訪客打招呼，順便說台北今天是幾號。
async fn hello() -> laravel::Result<String> {
    let today = app::market::today()?;

    Ok(format!("你好！台北今天是 {today}。"))
}

fn routes(route: &mut Router) {
    route.get("/hello", hello);
}

fn main() -> ExitCode {
    app::configure()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
