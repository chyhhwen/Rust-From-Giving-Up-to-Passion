use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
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

/// 測試用的一天股價：開 100、最高 105、最低 95、收 102，日期是今天。（第 27 天）
#[factory(DailyPrice)]
pub struct DailyPriceFactory;

impl DailyPriceFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<DailyPrice> {
        create!(DailyPrice {
            stock: Stock::factory(),
            date: laravel::time::today(),
            open: Decimal::from(100),
            high: Decimal::from(105),
            low: Decimal::from(95),
            close: Decimal::from(102),
            change: Decimal::from(2),
            volume: 1_000_000,
        })
    }
}
