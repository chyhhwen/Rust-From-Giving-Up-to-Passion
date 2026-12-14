//! Day 20 題 1：我的委託
//!
//! 執行你的練習：cargo run --bin q1，登入後打開 http://127.0.0.1:8000/orders
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 寫 orders::index：
//!   1. 從 user.orders() 開始查，只會查到這個使用者的委託。
//!   2. .with(Order::stock) 一起載入股票（模板要顯示代號和名稱），新的在上面，每頁 20 筆。
//!   3. 回傳 view("orders.index", data! { orders, trade_date => Order::next_trade_date()? })。
//! 提示：Order::query() 會查到所有人的委託，不要用它。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code)]

use std::process::ExitCode;

use laravel::auth::Authenticate;
use laravel::prelude::*;

mod orders {
    use app::models::{Order, User};
    use laravel::prelude::*;
    use laravel::view::View;

    /// 自己的委託，新的在上面。`user.orders()` 只會查到這個使用者的。
    pub async fn index(user: Authenticated<User>) -> laravel::Result<View> {
        todo!()
    }
}

fn routes(route: &mut Router) {
    route.get("/", app::http::handlers::welcome::show);
    app::routes::web::members(route);
    app::routes::web::trading(route);

    route.middleware(Authenticate).group(|route| {
        route.get("/orders", orders::index);
    });
}

fn main() -> ExitCode {
    app::base()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
