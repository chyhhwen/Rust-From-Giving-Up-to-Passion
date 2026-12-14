//! Day 20 題 2：取消委託
//!
//! 執行你的練習：cargo run --bin q2，登入後打開 http://127.0.0.1:8000/orders
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 題 1 的答案已經在下面了。今天讓「取消」可以用：
//!   1. OrderPolicy::delete：自己的委託 Access::allow()，別人的 Access::deny_as_not_found()。
//!   2. has_opened：laravel::now().timestamp() 有沒有到 market::opening(order.trade_date)?。
//!   3. cancel：在 db::transaction 裡先 User::lock(order.user_id)，再重新讀一次「還在等待中」的這筆委託，
//!      讀不到或已經開盤就回傳 false；不然退回 order.reserved，委託改成 Cancelled、reserved 改成 0，回傳 true。
//!   4. destroy：先 user.authorize(OrderPolicy::delete, &order).await?，再 cancel，
//!      成功顯示「委託已取消，保留的現金退回來了。」，不然「這筆委託已經不能取消了。」
//!   5. 加上路由 DELETE /orders/{order}，index 多傳 can_cancel => true，模板才會顯示「取消」。
//! 提示：網址上的 {order} 會自動用 id 找出 Order，找不到就是 404。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code)]

use std::process::ExitCode;

use laravel::auth::Authenticate;
use laravel::prelude::*;

mod orders {
    use app::market;
    use app::models::{Order, OrderStatus, User};
    use laravel::auth::{Access, policy};
    use laravel::db;
    use laravel::model::update;
    use laravel::prelude::*;
    use laravel::view::View;

    /// 誰可以取消哪一筆委託。別人的委託回 404，就像它不存在一樣，不讓人知道有這筆。
    pub struct OrderPolicy;

    #[policy]
    impl OrderPolicy {
        pub fn delete(user: &User, order: &Order) -> Access {
            // 題 2-1
            todo!()
        }
    }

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
            // 題 2-5：有取消的路由以後，多傳 can_cancel => true。
            data! { orders, trade_date => Order::next_trade_date()? },
        ))
    }

    /// 這筆委託的交易日開盤了沒有。開盤後就不能取消。
    fn has_opened(order: &Order) -> laravel::Result<bool> {
        // 題 2-2
        todo!()
    }

    /// 交易日還沒開盤時取消委託，退回保留的現金，回傳有沒有取消。
    async fn cancel(order: &Order) -> laravel::Result<bool> {
        // 題 2-3
        todo!()
    }

    pub async fn destroy(user: Authenticated<User>, order: Order) -> laravel::Result<Redirect> {
        // 題 2-4
        todo!()
    }
}

fn routes(route: &mut Router) {
    route.get("/", app::http::handlers::welcome::show);
    app::routes::web::members(route);
    app::routes::web::trading(route);

    route.middleware(Authenticate).group(|route| {
        route.get("/orders", orders::index);
        // 題 2-5
    });
}

fn main() -> ExitCode {
    app::base()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
