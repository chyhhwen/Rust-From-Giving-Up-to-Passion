//! Day 20 題 1 參考解答
//!
//! 執行：cargo run --example q1，登入後打開 http://127.0.0.1:8000/orders

use std::process::ExitCode;

use laravel::auth::Authenticate;
use laravel::prelude::*;

mod orders {
    use app::models::{Order, User};
    use laravel::prelude::*;
    use laravel::view::View;

    /// 自己的委託，新的在上面。`user.orders()` 只會查到這個使用者的。
    pub async fn index(user: Authenticated<User>) -> laravel::Result<View> {
        let orders = user
            .orders()
            .with(Order::stock)
            .order_by(Order::id.desc())
            .paginate(20)
            .await?;

        Ok(view(
            "orders.index",
            data! { orders, trade_date => Order::next_trade_date()? },
        ))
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
