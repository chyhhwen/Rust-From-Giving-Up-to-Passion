//! Day 18 題 1 參考解答
//!
//! 執行：cargo run --example q1，登入後打開 http://127.0.0.1:8000/stocks/2301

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
    use app::market;
    use app::models::{Charges, Side, Stock, User};
    use laravel::numeric::Decimal;
    use laravel::prelude::*;
    use laravel::validation::invalid;
    use serde::Serialize;

    /// 從 `anyone` 改成 `authenticated`：只有登入的人能送。
    #[laravel::input]
    #[validate(authenticated)]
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
            let cost = charges.cost();

            match self.side {
                Side::Buy if cost > user.cash => invalid!(quantity => format!("現金不足，含手續費需要 {} 元。", market::format_twd(cost))),
                Side::Sell if self.quantity > user.sellable(stock).await? => invalid!(quantity => "可以賣的股數不足。"),
                _ => Ok(charges),
            }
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

    // 股票和下單都要登入。股票列表照用 app 裡的，股票頁和試算換成上面的。
    route.middleware(Authenticate).group(|route| {
        route.get("/stocks", app::http::handlers::stocks::index);
        route.get("/stocks/{stock}", stocks::show);
        route.post("/order-previews", order_previews::store);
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
