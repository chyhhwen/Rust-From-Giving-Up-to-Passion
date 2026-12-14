//! Day 18 題 2：送出委託
//!
//! 執行你的練習：cargo run --bin q2，登入後打開 http://127.0.0.1:8000/stocks/2301
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 題 1 的答案已經在下面了，NewOrder 搬到 orders 裡，加上了 fills = Order。今天讓試算可以真的送出：
//!   1. orders::next_trade_date()：台北時間 9 點以前算今天，之後算明天，遇到週末往後跳。
//!      用 laravel::now().in_tz(market::TIMEZONE)?，和 market::OPENS_AT 比。
//!   2. order_previews::store 的 Preview 加上 trade_date。模板看到交易日，就會顯示「送出委託」的按鈕。
//!   3. orders::store：再檢查一次，買進時先從現金扣掉 charges.cost()（存在 reserved），賣出 reserved 是 0；
//!      再 create!(Order { user: &user, reserved, trade_date, ..form })，
//!      最後 Redirect::back().with("status", "委託已送出，… 開盤後用當天的股價撮合。")。
//!   4. 加上路由 POST /orders。
//! 提示：Authenticated<User> 裡面就是 User，let Authenticated(mut user) = user; 拿出來才能 user.add_cash(...)。
//!      is_weekend、tomorrow 在 laravel::time::Dates。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code)]

use std::process::ExitCode;

use laravel::auth::Authenticate;
use laravel::prelude::*;

mod stocks {
    use app::models::{DailyPrice, Stock, User};
    use laravel::prelude::*;
    use laravel::view::View;

    /// 股票頁多帶兩個數字給模板：手上的現金、這支股票可以賣幾股。
    pub async fn show(user: Authenticated<User>, stock: Stock) -> laravel::Result<View> {
        let prices = stock
            .prices()
            .order_by(DailyPrice::date.desc())
            .limit(20)
            .get()
            .await?;

        let sellable = user.sellable(&stock).await?;

        Ok(view(
            "stocks.show",
            data! { stock, prices, sellable, cash => user.cash },
        ))
    }
}

mod order_previews {
    use app::models::{Charges, User};
    use laravel::prelude::*;
    use laravel::time::civil::Date;
    use serde::Serialize;

    use crate::orders::{self, NewOrder};

    /// 帶回股票頁的試算結果。
    #[derive(Serialize)]
    struct Preview {
        #[serde(flatten)]
        order: NewOrder,
        #[serde(flatten)]
        charges: Charges,
        cost: i64,
        proceeds: i64,
        // 題 2-2：加上 trade_date: Date。
    }

    pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewOrder>) -> laravel::Result<Redirect> {
        let stock = form.stock().await?;
        let charges = form.check(&user, &stock).await?;

        let preview = Preview {
            cost: charges.cost(),
            proceeds: charges.proceeds(),
            charges,
            order: form,
        };

        Ok(Redirect::back().with("preview", preview))
    }
}

mod orders {
    use app::market;
    use app::models::{Charges, Order, Side, Stock, User};
    use laravel::model::create;
    use laravel::numeric::Decimal;
    use laravel::prelude::*;
    use laravel::time::Dates;
    use laravel::time::civil::Date;
    use laravel::validation::invalid;
    use serde::Serialize;

    /// 試算和送出委託用同一個表單，只有登入的人能送。
    /// `fills = Order`：每個欄位會填進 `Order` 同名的欄位，`create!` 可以用 `..form` 一次帶進去。
    #[laravel::input(fills = Order)]
    #[validate(authenticated)]
    #[derive(Clone, Serialize)]
    pub struct NewOrder {
        #[validate(required, exists(Stock::id))]
        stock_id: i64,
        #[validate(required.message("請選擇買進或賣出。"), invalid = "請選擇買進或賣出。")]
        side: Side,
        #[validate(
            required.message("請輸入價格。"),
            min_value(0.01).message("價格要大於 0。"),
            max_value(9_999.95).message("價格太高了。"),
            decimal(0, 2).message("價格最多兩位小數。"),
            invalid = "價格要是數字。",
        )]
        price: Decimal,
        #[validate(
            required.message("請輸入股數。"),
            min_value(1).message("最少 1 股。"),
            max_value(499_000).message("一筆最多 499,000 股。"),
            invalid = "股數要是整數。",
        )]
        quantity: i64,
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


    /// 還沒開盤的下一個交易日：台北時間 9 點以前算今天，之後算明天，遇到週末往後跳。
    /// 系統不知道國定假日，假日的委託會等到下一次有股價的那天。
    pub fn next_trade_date() -> laravel::Result<Date> {
        // 題 2-1
        todo!()
    }

    /// 再檢查一次（從試算到送出之間，錢可能已經花掉了），買進先保留現金，再存下委託。
    pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewOrder>) -> laravel::Result<Redirect> {
        // 題 2-3
        todo!()
    }
}

fn routes(route: &mut Router) {
    route.get("/", app::http::handlers::welcome::show);
    app::routes::web::members(route);

    // 股票和下單都要登入。股票列表照用 app 裡的，股票頁和試算換成上面的。
    route.middleware(Authenticate).group(|route| {
        route.get("/stocks", app::http::handlers::stocks::index);
        route.get("/stocks/{stock}", stocks::show);
        route.post("/order-previews", order_previews::store);
        // 題 2-4
    });
}

fn main() -> ExitCode {
    // app::base() 還沒有路由，所以這裡的 /stocks/{stock} 不會跟 app 裡的撞在一起。
    app::base()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
