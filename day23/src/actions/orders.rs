use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::models::{DailyPrice, Holding, Order, OrderStatus, Side, Stock, User};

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

/// 用 `date` 的股價撮合等這天（或更早）的買進委託，回傳處理了幾筆。（第 22 天）
/// 賣出和沒成交的委託第 23 天才處理。
pub async fn settle(date: Date) -> laravel::Result<usize> {
    let orders = Order::query()
        .filter(Order::pending() & Order::side.eq(Side::Buy) & Order::trade_date.le(date))
        .order_by(Order::id)
        .get()
        .await?;

    for order in &orders {
        settle_one(order, date).await?;
    }

    Ok(orders.len())
}

async fn settle_one(order: &Order, date: Date) -> laravel::Result<()> {
    db::transaction(async |_| {
        let user = User::lock(order.user_id).await?;

        // 拿到鎖以後再讀一次：等鎖的時候，這筆委託可能已經被取消了。
        let order = Order::query()
            .filter(Order::id.eq(order.id) & Order::pending())
            .first()
            .await?;

        let Some(order) = order else {
            return Ok(());
        };

        let day = DailyPrice::first_where(DailyPrice::stock_id.eq(order.stock_id) & DailyPrice::date.eq(date)).await?;

        match day.and_then(|day| order.fill_price(&day)) {
            Some(price) => fill(user, order, price, date).await,
            None => Ok(()),
        }
    })
    .await
}

/// 用 `price` 買進成交，更新持股和現金。要在拿著使用者鎖的 transaction 裡呼叫。
async fn fill(mut user: User, mut order: Order, price: Decimal, date: Date) -> laravel::Result<()> {
    let stock = Stock::find_or_fail(order.stock_id).await?;
    let charges = stock.charges(order.side, &price, order.quantity);

    let mut holding = Holding::first_or_create(
        Holding::user_id.eq(user.id) & Holding::stock_id.eq(stock.id),
        create!(Holding {
            quantity: 0,
            cost: 0,
            ..
        }),
    )
    .await?;

    update!(holding { quantity += order.quantity, cost += charges.cost() }).await?;
    // 用限價保留的錢，減掉實際花的，多的退回現金。
    user.add_cash(order.reserved - charges.cost()).await?;

    update!(order {
        status: OrderStatus::Filled,
        reserved: 0,
        filled_price: price,
        amount: charges.amount,
        fee: charges.fee,
        tax: charges.tax,
        settled_on: date,
    })
    .await
}
