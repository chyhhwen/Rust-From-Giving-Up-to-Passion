use laravel::auth::{Access, policy};
use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::{Dates, Timestamp};
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::market;
use crate::models::{DailyPrice, Stock, StockKind, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Buy,
    Sell,
}

/// 委託的狀態：等待中、成交（第 22 天）、失效（第 23 天）、已取消（第 20 天）。
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Pending,
    Filled,
    Expired,
    Cancelled,
}

/// 一筆委託：誰、哪支股票、買或賣、限價、股數。成交以後才會填 `filled_price` 到 `settled_on`。
#[model]
pub struct Order {
    pub id: i64,
    pub user_id: i64,
    pub stock_id: i64,
    pub side: Side,
    pub price: Decimal,
    pub quantity: i64,
    /// 買進委託先保留的現金。
    pub reserved: i64,
    /// 最早可以成交的交易日。
    pub trade_date: Date,
    #[default]
    pub status: OrderStatus,
    pub filled_price: Option<Decimal>,
    #[default]
    pub amount: i64,
    #[default]
    pub fee: i64,
    #[default]
    pub tax: i64,
    /// 用哪一天的股價成交或失效。
    pub settled_on: Option<Date>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub stock: BelongsTo<Stock>,
}

impl Order {
    /// 還在等待撮合的委託。
    pub fn pending() -> Condition {
        Order::status.eq(OrderStatus::Pending)
    }

    /// 這筆委託的交易日開盤了沒有。開盤後就不能取消。
    pub fn has_opened(&self) -> laravel::Result<bool> {
        Ok(laravel::now().timestamp() >= market::opening(self.trade_date)?)
    }

    /// 第 5 天的撮合規則：用 `day` 的開盤、最高、最低價撮合，回傳成交價，不成交時回傳 `None`。
    pub fn fill_price(&self, day: &DailyPrice) -> Option<Decimal> {
        if self.quantity > day.volume {
            return None;
        }

        match self.side {
            Side::Buy if day.is_locked_up() => None,
            Side::Buy if day.open <= self.price => Some(day.open.clone()),
            Side::Buy if day.low <= self.price => Some(self.price.clone()),
            Side::Sell if day.is_locked_down() => None,
            Side::Sell if day.open >= self.price => Some(day.open.clone()),
            Side::Sell if day.high >= self.price => Some(self.price.clone()),
            _ => None,
        }
    }

    /// 還沒開盤的下一個交易日：台北時間 9 點以前算今天，之後算明天，遇到週末往後跳。
    /// 系統不知道國定假日，假日的委託會等到下一次有股價的那天。
    pub fn next_trade_date() -> laravel::Result<Date> {
        let now = laravel::now().in_tz(market::TIMEZONE)?;
        let mut date = now.date();

        if now.time() >= market::OPENS_AT {
            date = date.tomorrow()?;
        }

        while date.is_weekend() {
            date = date.tomorrow()?;
        }

        Ok(date)
    }
}

/// 誰可以取消哪一筆委託。別人的委託回 404，就像它不存在一樣。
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

/// 一筆交易的成交金額、手續費和證交稅，單位都是元。
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Charges {
    pub amount: i64,
    pub fee: i64,
    pub tax: i64,
}

impl Charges {
    /// 手續費 0.1425%，整股最低 20 元、零股最低 1 元；賣出另收證交稅。
    pub fn new(side: Side, kind: StockKind, price: &Decimal, quantity: i64) -> Self {
        let amount = market::value(price, quantity);
        let minimum_fee = if quantity < 1_000 { 1 } else { 20 };

        Self {
            amount,
            fee: (amount * 1_425 / 1_000_000).max(minimum_fee),
            tax: match side {
                Side::Buy => 0,
                Side::Sell => amount * kind.tax_per_mille() / 1_000,
            },
        }
    }

    /// 買進要付的錢。
    pub fn cost(&self) -> i64 {
        self.amount + self.fee
    }

    /// 賣出拿到的錢。
    pub fn proceeds(&self) -> i64 {
        self.amount - self.fee - self.tax
    }
}

/// 測試用的委託：限價 100 買 1,000 股，保留 100,142 元，交易日是今天。（第 27 天）
#[factory(Order)]
pub struct OrderFactory;

impl OrderFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Order> {
        create!(Order {
            user: User::factory(),
            stock: Stock::factory(),
            side: Side::Buy,
            price: Decimal::from(100),
            quantity: 1_000,
            reserved: 100_142,
            trade_date: laravel::time::today(),
        })
    }

    /// 改成賣單：賣單不保留現金。
    pub fn sell(self) -> Self {
        self.state(|order, _| order.side(Side::Sell).reserved(0))
    }
}
