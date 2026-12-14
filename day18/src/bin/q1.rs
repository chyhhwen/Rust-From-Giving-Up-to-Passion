//! Day 18 題 1：下單前先登入，再看看錢夠不夠、股票夠不夠
//!
//! 執行你的練習：cargo run --bin q1 -- migrate，再 cargo run --bin q1，登入後打開 http://127.0.0.1:8000/stocks/2301
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 要做的事：
//!   1. stocks::show 多收一個 user: Authenticated<User>，把 user.cash 和 user.sellable(&stock) 交給模板，
//!      名字叫 cash 和 sellable。模板看到 cash 就會顯示「現金 … 元，可以賣 … 股。」
//!   2. NewOrder 的 #[validate(anyone)] 改成 #[validate(authenticated)]。
//!   3. 寫完 NewOrder::check 的最後一段：
//!      買進時 charges.cost() 比 user.cash 多，就 invalid!(quantity => "現金不足，含手續費需要 … 元。")，
//!      金額用 market::format_twd 加千分位；賣出時股數比 user.sellable(stock) 多，就 invalid!(quantity => "可以賣的股數不足。")。
//!   4. 在 routes 裡把股票列表、股票頁和試算包進 route.middleware(Authenticate).group(...)。
//! 提示：app::routes::web::members 已經有註冊、登入的路由，直接呼叫它就好。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code)]

use std::process::ExitCode;

use laravel::auth::Authenticate;
use laravel::prelude::*;

mod stocks {
    use app::models::{DailyPrice, Stock, User};
    use laravel::prelude::*;
    use laravel::view::View;

    /// 股票頁多帶兩個數字給模板：手上的現金、這支股票可以賣幾股。
    pub async fn show(stock: Stock) -> laravel::Result<View> {
        let prices = stock
            .prices()
            .order_by(DailyPrice::date.desc())
            .limit(20)
            .get()
            .await?;

        // 題 1-1：再加上 cash 和 sellable。
        Ok(view("stocks.show", data! { stock, prices }))
    }
}

mod order_previews {
    use app::market;
    use app::models::{Charges, Side, Stock, User};
    use laravel::numeric::Decimal;
    use laravel::prelude::*;
    use laravel::validation::invalid;
    use serde::Serialize;

    /// 題 1-2：只有登入的人能送。
    #[laravel::input]
    #[validate(anyone)]
    #[derive(Serialize)]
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

            // 題 1-3：買進看現金夠不夠，賣出看股數夠不夠。
            todo!()
        }
    }

    #[derive(Serialize)]
    struct Preview {
        #[serde(flatten)]
        order: NewOrder,
        #[serde(flatten)]
        charges: Charges,
        cost: i64,
        proceeds: i64,
    }

    pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewOrder>) -> laravel::Result<Redirect> {
        let stock = Stock::find_or_fail(form.stock_id).await?;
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

fn routes(route: &mut Router) {
    route.get("/", app::http::handlers::welcome::show);
    app::routes::web::members(route);

    // 題 1-4：股票和下單都要登入。股票列表照用 app 裡的，股票頁和試算換成上面的。
    route.get("/stocks", app::http::handlers::stocks::index);
    route.get("/stocks/{stock}", stocks::show);
    route.post("/order-previews", order_previews::store);
}

fn main() -> ExitCode {
    // app::base() 還沒有路由，所以這裡的 /stocks/{stock} 不會跟 app 裡的撞在一起。
    app::base()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
