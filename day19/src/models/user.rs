use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{HasMany, model, update};
use laravel::time::Timestamp;

use crate::models::{Holding, Order, Side, Stock};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    /// 雜湊過的密碼。`serde(skip)` 讓它不會跑進模板或 JSON。
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    /// 現金，資料表的預設值是 1,000,000 元。
    #[default]
    pub cash: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub orders: HasMany<Order>,
    #[has_many]
    pub holdings: HasMany<Holding>,
}

impl User {
    /// 現金加上 `amount`，負數就是扣掉。
    pub async fn add_cash(&mut self, amount: i64) -> laravel::Result<()> {
        let user = self;

        update!(user { cash += amount }).await
    }

    /// 持有的 `stock` 裡，還沒有被等待中的賣出委託占用的股數。
    pub async fn sellable(&self, stock: &Stock) -> laravel::Result<i64> {
        let held = self
            .holdings()
            .filter(Holding::stock_id.eq(stock.id))
            .value(Holding::quantity)
            .await?;

        let selling: Option<i64> = self
            .orders()
            .filter(Order::pending() & Order::stock_id.eq(stock.id) & Order::side.eq(Side::Sell))
            .sum(Order::quantity)
            .await?;

        Ok(held.unwrap_or(0) - selling.unwrap_or(0))
    }
}
