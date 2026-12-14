//! Day 16 題 1：試算表單
//!
//! 執行你的練習：cargo run --bin q1，然後打開 http://127.0.0.1:8000/stocks/2301
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 股票頁的表單（resources/views/stocks/show.html）已經寫好了，它會 POST 到 /order-previews。
//!   1. 替 NewOrder 的每個欄位加上 #[validate(...)] 規則和中文訊息：
//!      stock_id：required, exists(Stock::id)
//!      side：沒填「請選擇買進或賣出。」，不是 buy/sell 也是「請選擇買進或賣出。」（invalid = "..."）
//!      price：沒填「請輸入價格。」、小於 0.01「價格要大於 0。」、大於 9,999.95「價格太高了。」、
//!             超過兩位小數「價格最多兩位小數。」、不是數字「價格要是數字。」
//!      quantity：沒填「請輸入股數。」、小於 1「最少 1 股。」、大於 499,000「一筆最多 499,000 股。」、
//!                不是整數「股數要是整數。」
//!   2. store：用 Stock::find_or_fail 找股票，stock.charges(...) 算費用，
//!      做出 Preview，回傳 Redirect::back().with("preview", preview)。
//! 提示：規則寫法像 min_value(0.01).message("價格要大於 0。")，同一個欄位的規則用逗號隔開。

#![allow(unused_variables, unused_imports, dead_code)]

use std::process::ExitCode;

use laravel::prelude::*;

mod order_previews {
    use app::models::{Charges, Side, Stock};
    use laravel::numeric::Decimal;
    use laravel::prelude::*;
    use serde::Serialize;

    /// 試算表單送來的欄位，和每個欄位的規則。錯誤訊息用中文。
    /// 還沒有會員，所以誰都可以送（`anyone`）；第 17 天會改成登入的人才行。
    #[laravel::input]
    #[validate(anyone)]
    #[derive(Serialize)]
    pub struct NewOrder {
        stock_id: i64,
        side: Side,
        price: Decimal,
        quantity: i64,
    }

    /// 帶回股票頁的試算結果。`flatten` 讓模板可以直接寫 `preview.price`、`preview.fee`。
    #[derive(Serialize)]
    struct Preview {
        #[serde(flatten)]
        order: NewOrder,
        #[serde(flatten)]
        charges: Charges,
        cost: i64,
        proceeds: i64,
    }

    /// 算出費用，放進 session 帶回上一頁。
    pub async fn store(Valid(form): Valid<NewOrder>) -> laravel::Result<Redirect> {
        todo!("題 1：試算")
    }
}

fn routes(route: &mut Router) {
    route.post("/order-previews", order_previews::store);
}

fn main() -> ExitCode {
    app::configure()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
