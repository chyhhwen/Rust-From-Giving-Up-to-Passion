use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Charges, Order, OrderPolicy, Side, Stock, User};
use crate::{actions, market};

/// 試算和送出委託用同一個表單，只有登入的人能送。
/// `fills = Order`：每個欄位會填進 `Order` 同名的欄位，`create!` 可以用 `..form` 一次帶進去。
#[laravel::input(fills = Order)]
#[validate(authenticated)]
#[derive(Clone, Serialize)]
pub struct NewOrder {
    #[validate(required, exists(Stock::id))]
    pub stock_id: i64,
    #[validate(required.message("請選擇買進或賣出。"), invalid = "請選擇買進或賣出。")]
    pub side: Side,
    #[validate(
        required.message("請輸入價格。"),
        min_value(0.01).message("價格要大於 0。"),
        max_value(9_999.95).message("價格太高了。"),
        decimal(0, 2).message("價格最多兩位小數。"),
        invalid = "價格要是數字。",
    )]
    pub price: Decimal,
    #[validate(
        required.message("請輸入股數。"),
        min_value(1).message("最少 1 股。"),
        max_value(499_000).message("一筆最多 499,000 股。"),
        invalid = "股數要是整數。",
    )]
    pub quantity: i64,
}

impl NewOrder {
    pub async fn stock(&self) -> laravel::Result<Stock> {
        Stock::find_or_fail(self.stock_id).await
    }

    /// 用證交所的規則和使用者手上的錢、股票檢查這筆委託，回傳用限價算出的費用。
    pub async fn check(&self, user: &User, stock: &Stock) -> laravel::Result<Charges> {
        let tick = stock.tick(&self.price);

        if !(&self.price / &tick).is_integer() {
            invalid!(price => format!("這個價位的價格要是 {tick} 元的倍數。"));
        }

        // 第 29 天：價格不能超過漲跌停。還沒有股價的股票不知道前一天收多少，就不檢查。
        if let Some(close) = stock.previous_close(Order::next_trade_date()?).await? {
            let up = stock.kind.limit_up(&close);
            let down = stock.kind.limit_down(&close);

            if self.price > up {
                invalid!(price => format!("漲停價是 {up} 元，價格不能更高。"));
            }

            if self.price < down {
                invalid!(price => format!("跌停價是 {down} 元，價格不能更低。"));
            }
        }

        if self.quantity > 1_000 && self.quantity % 1_000 != 0 {
            invalid!(quantity => "超過 1,000 股時要是 1,000 的倍數，零股請另外下單。");
        }

        let charges = stock.charges(self.side, &self.price, self.quantity);
        let cost = charges.cost();

        match self.side {
            Side::Buy if cost > user.cash => invalid!(quantity => format!("現金不足，含手續費需要 {} 元。", market::format_twd(cost))),
            Side::Sell if self.quantity > user.sellable(stock).await? => invalid!(quantity => "可以賣的股數不足。"),
            _ => Ok(charges),
        }
    }
}

/// 自己的委託，新的在上面。`user.orders()` 只會查到這個使用者的。
pub async fn index(user: Authenticated<User>) -> laravel::Result<View> {
    let orders = user
        .orders()
        .with(Order::stock)
        .order_by(Order::id.desc())
        .paginate(20)
        .await?;

    Ok(view(
        "orders.index",
        data! { orders, trade_date => Order::next_trade_date()? },
    ))
}

/// 鎖住使用者以後才檢查現金和股數，兩個同時送出的委託就不會用掉同一筆錢。
/// 保留現金和存下委託在同一個 transaction 裡：一個失敗，另一個也不算數。
pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewOrder>) -> laravel::Result<Redirect> {
    let stock = form.stock().await?;

    let order = db::transaction(async |_| {
        let mut user = User::lock(user.id).await?;
        let charges = form.check(&user, &stock).await?;

        let reserved = match form.side {
            Side::Buy => charges.cost(),
            Side::Sell => 0,
        };

        user.add_cash(-reserved).await?;

        create!(Order {
            user: &user,
            reserved,
            trade_date: Order::next_trade_date()?,
            ..form
        })
        .await
    })
    .await?;

    let status = format!("委託已送出，{} 開盤後用當天的股價撮合。", order.trade_date);

    Ok(Redirect::back().with("status", status))
}

/// 取消委託。別人的委託在 `authorize` 就回 404 了。
pub async fn destroy(user: Authenticated<User>, order: Order) -> laravel::Result<Redirect> {
    user.authorize(OrderPolicy::delete, &order).await?;

    let status = if actions::orders::cancel(&order).await? {
        "委託已取消，保留的現金退回來了。"
    } else {
        "這筆委託已經不能取消了。"
    };

    Ok(Redirect::back().with("status", status))
}
