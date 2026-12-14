//! Day 9 題 1：第一個路由
//!
//! 執行你的練習：cargo run --bin q1（不加參數就是啟動網站，按 Ctrl+C 停止）
//! 看路由：cargo run --bin q1 -- route:list
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 第一次跑之前，先照 README 準備 .env 和金鑰。
//! 寫 hello：回傳「你好！台北今天是 2026-12-14。」這樣的文字，日期用 app::market::today()。
//! 路由已經接好了：GET /hello 會呼叫 hello。打開 http://127.0.0.1:8000/hello 看看。
//! 提示：today() 回傳 laravel::Result<Date>，可以用 ?；Date 印出來就是 2026-12-14。

#![allow(unused_imports)]

use std::process::ExitCode;

use laravel::prelude::*;

/// 跟訪客打招呼，順便說台北今天是幾號。
async fn hello() -> laravel::Result<String> {
    todo!("題 1：跟訪客打招呼")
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
