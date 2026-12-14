use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::models::Stock;

#[model]
pub struct DailyPrice {
    pub id: i64,
    pub stock_id: i64,
    pub date: Date,
    pub open: Decimal,
    pub high: Decimal,
    pub low: Decimal,
    pub close: Decimal,
    pub change: Decimal,
    pub volume: i64,

    #[belongs_to]
    pub stock: BelongsTo<Stock>,
}

impl DailyPrice {
    /// 整天只有一個上漲的價格，像是鎖漲停、沒有人賣。
    pub fn is_locked_up(&self) -> bool {
        self.high == self.low && self.change > Decimal::from(0)
    }

    /// 整天只有一個下跌的價格，像是鎖跌停、沒有人買。
    pub fn is_locked_down(&self) -> bool {
        self.high == self.low && self.change < Decimal::from(0)
    }
}
