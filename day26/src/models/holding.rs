use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::market;
use crate::models::{Stock, User};

/// 使用者手上的一支股票。買進成交後才會有（第 22 天）。
#[model]
pub struct Holding {
    pub id: i64,
    pub user_id: i64,
    pub stock_id: i64,
    pub quantity: i64,
    /// 剩下這些股票買進時花的錢，含手續費。
    pub cost: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub stock: BelongsTo<Stock>,
}

impl Holding {
    /// 用最新收盤價算的市值，小數捨去。要先載入 `stock.latest_price`，還沒有股價時用成本。（第 24 天）
    pub fn value(&self) -> i64 {
        self.stock
            .latest_price
            .as_ref()
            .map(|price| market::value(&price.close, self.quantity))
            .unwrap_or(self.cost)
    }
}
