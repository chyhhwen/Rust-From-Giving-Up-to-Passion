use laravel::model::{Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Charges, DailyPrice, Side};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StockKind {
    Common,
    Etf,
}

impl StockKind {
    /// 這個系統不交易的回傳 `None`：TDR、特別股、ETN、債券 ETF 和外幣計價的 ETF 等等。
    pub fn from_code(code: &str) -> Option<Self> {
        let digits = code.trim_end_matches(['A', 'L', 'R', 'T', 'U']);

        if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }

        if digits.starts_with("00") {
            return Some(Self::Etf);
        }

        let is_common = code.len() == 4 && code == digits && !code.starts_with('0') && !code.starts_with("91");

        is_common.then_some(Self::Common)
    }

    /// 證交所在 `price` 這個價位的升降單位。
    pub fn tick(self, price: &Decimal) -> Decimal {
        let cents = match (self, price.to_i64().unwrap_or(i64::MAX)) {
            (Self::Common, ..10) => 1,
            (Self::Common, ..50) => 5,
            (Self::Common, ..100) => 10,
            (Self::Common, ..500) => 50,
            (Self::Common, ..1_000) => 100,
            (Self::Common, _) => 500,
            (Self::Etf, ..50) => 1,
            (Self::Etf, _) => 5,
        };

        Decimal::from(cents) / Decimal::from(100)
    }

    /// 漲停價：前一天收盤價的 1.1 倍，往下對齊到那個價位的升降單位。（第 29 天）
    pub fn limit_up(self, close: &Decimal) -> Decimal {
        let raw = close * Decimal::from(11) / Decimal::from(10);
        let tick = self.tick(&raw);
        // 正數的 to_i64 會把小數捨去，就是往下對齊。
        let steps = (&raw / &tick).to_i64().expect("價格放得進 i64");

        (tick * Decimal::from(steps)).with_scale(2)
    }

    /// 跌停價：前一天收盤價的 0.9 倍，往上對齊到那個價位的升降單位。（第 29 天）
    pub fn limit_down(self, close: &Decimal) -> Decimal {
        let raw = close * Decimal::from(9) / Decimal::from(10);
        let tick = self.tick(&raw);
        let ratio = &raw / &tick;
        let mut steps = ratio.to_i64().expect("價格放得進 i64");

        // 剛好在一格上就不動，不在格子上就往上一格。
        if !ratio.is_integer() {
            steps += 1;
        }

        (tick * Decimal::from(steps)).with_scale(2)
    }

    /// 賣出時的證交稅，單位是千分之一。
    pub fn tax_per_mille(self) -> i64 {
        match self {
            Self::Common => 3,
            Self::Etf => 1,
        }
    }
}

#[model(route_key = "code")]
pub struct Stock {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub kind: StockKind,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub prices: HasMany<DailyPrice>,
    #[has_one(latest_of_many = DailyPrice::date)]
    pub latest_price: HasOne<Option<DailyPrice>>,
}

impl Stock {
    pub fn tick(&self, price: &Decimal) -> Decimal {
        self.kind.tick(price)
    }

    pub fn charges(&self, side: Side, price: &Decimal, quantity: i64) -> Charges {
        Charges::new(side, self.kind, price, quantity)
    }

    /// `date` 以前最近一天的收盤價，算漲跌停用；還沒有股價時是 `None`。（第 29 天）
    pub async fn previous_close(&self, date: Date) -> laravel::Result<Option<Decimal>> {
        DailyPrice::query()
            .filter(DailyPrice::stock_id.eq(self.id))
            .filter(DailyPrice::date.lt(date))
            .order_by(DailyPrice::date.desc())
            .value(DailyPrice::close)
            .await
    }
}

/// 測試用的假股票：隨機的四位數代號和公司名稱，普通股。（第 27 天）
#[factory(Stock)]
pub struct StockFactory;

impl StockFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Stock> {
        create!(Stock {
            code: fake.unique().number(1101..=8999).to_string(),
            name: fake.company(),
            kind: StockKind::Common,
        })
    }
}
