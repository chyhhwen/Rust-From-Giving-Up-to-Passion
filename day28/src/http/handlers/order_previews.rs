use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::http::handlers::orders::NewOrder;
use crate::models::{Charges, Order, User};

/// 帶回股票頁的試算結果。
#[derive(Serialize)]
struct Preview {
    #[serde(flatten)]
    order: NewOrder,
    #[serde(flatten)]
    charges: Charges,
    cost: i64,
    proceeds: i64,
    /// 有交易日，模板才會顯示「送出委託」。
    trade_date: Date,
}

/// 檢查委託、算出費用和交易日，放進 session 帶回股票頁給使用者確認。這一步不會動到現金。
pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewOrder>) -> laravel::Result<Redirect> {
    let stock = form.stock().await?;
    let charges = form.check(&user, &stock).await?;

    let preview = Preview {
        cost: charges.cost(),
        proceeds: charges.proceeds(),
        charges,
        trade_date: Order::next_trade_date()?,
        order: form,
    };

    Ok(Redirect::back().with("preview", preview))
}
