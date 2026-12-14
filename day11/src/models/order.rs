use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::market;
use crate::models::StockKind;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Buy,
    Sell,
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
