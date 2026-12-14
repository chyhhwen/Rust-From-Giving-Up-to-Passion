//! Day 9 題 2：網址裡的參數
//!
//! 執行你的練習：cargo run --bin q2，然後打開 http://127.0.0.1:8000/kinds/0050
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 1. 在 routes 裡加一條路由：GET /kinds/{code} 呼叫 show。
//! 2. 寫 show：用 StockKind::from_code 判斷代號（第 4 天的答案已經在 app::models 裡），
//!    回傳「0050：ETF，賣出時的證交稅是千分之 1。」這樣的文字。
//!    不交易的代號（例如 9105）回應 404 Not Found。
//! 提示：Params(code): Params<String> 會拿到網址裡 {code} 的部分。
//!       Option 後面接 .or_abort(404)?，None 就會變成 404。

#![allow(unused_variables, unused_imports, dead_code)]

use std::process::ExitCode;

use app::models::StockKind;
use laravel::prelude::*;

/// 說這個代號是哪一種股票。不交易的代號回應 404。
async fn show(Params(code): Params<String>) -> laravel::Result<String> {
    todo!("題 2：說這個代號是哪一種股票")
}

fn routes(route: &mut Router) {
    // 題 2：在這裡加上 GET /kinds/{code}
}

fn main() -> ExitCode {
    app::configure()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
