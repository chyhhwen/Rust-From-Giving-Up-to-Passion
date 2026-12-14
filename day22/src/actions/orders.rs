use laravel::db;
use laravel::model::update;

use crate::models::{Order, OrderStatus, User};

/// 交易日還沒開盤時取消委託，退回保留的現金，回傳有沒有取消。
pub async fn cancel(order: &Order) -> laravel::Result<bool> {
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

        if order.has_opened()? {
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
