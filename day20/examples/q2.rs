//! Day 20 題 2 參考解答
//!
//! 執行：cargo run --example q2，登入後打開 http://127.0.0.1:8000/orders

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
            if user.id == order.user_id {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            }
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
            // 有取消的路由了，讓模板顯示「取消」。
            data! { orders, trade_date => Order::next_trade_date()?, can_cancel => true },
        ))
    }

    /// 這筆委託的交易日開盤了沒有。開盤後就不能取消。
    fn has_opened(order: &Order) -> laravel::Result<bool> {
        Ok(laravel::now().timestamp() >= market::opening(order.trade_date)?)
    }

    /// 交易日還沒開盤時取消委託，退回保留的現金，回傳有沒有取消。
    async fn cancel(order: &Order) -> laravel::Result<bool> {
        db::transaction(async |_| {
            let mut user = User::lock(order.user_id).await?;

            // 拿到鎖以後再讀一次：等鎖的時候，這筆委託可能已經被取消了。
            let order = Order::query()
                .filter(Order::id.eq(order.id) & Order::pending())
                .first()
                .await?;

            let Some(mut order) = order else {
                return Ok(false);
            };

            if has_opened(&order)? {
                return Ok(false);
            }

            user.add_cash(order.reserved).await?;

            update!(order {
                status: OrderStatus::Cancelled,
                reserved: 0,
            })
            .await?;

            Ok(true)
        })
        .await
    }

    pub async fn destroy(user: Authenticated<User>, order: Order) -> laravel::Result<Redirect> {
        user.authorize(OrderPolicy::delete, &order).await?;

        let status = if cancel(&order).await? {
            "委託已取消，保留的現金退回來了。"
        } else {
            "這筆委託已經不能取消了。"
        };

        Ok(Redirect::back().with("status", status))
    }
}

fn routes(route: &mut Router) {
    route.get("/", app::http::handlers::welcome::show);
    app::routes::web::members(route);
    app::routes::web::trading(route);

    route.middleware(Authenticate).group(|route| {
        route.get("/orders", orders::index);
        route.delete("/orders/{order}", orders::destroy);
    });
}

fn main() -> ExitCode {
    app::base()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
