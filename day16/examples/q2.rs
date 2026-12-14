//! Day 16 題 2 參考解答
//!
//! 執行：cargo run --example q1，然後打開 http://127.0.0.1:8000/stocks/2301

use std::process::ExitCode;

use laravel::prelude::*;

mod order_previews {
    use app::models::{Charges, Side, Stock};
    use laravel::numeric::Decimal;
    use laravel::prelude::*;
    use laravel::validation::invalid;
    use serde::Serialize;

    /// 試算表單送來的欄位，和每個欄位的規則。錯誤訊息用中文。
    /// 還沒有會員，所以誰都可以送（`anyone`）；第 17 天會改成登入的人才行。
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
        /// 欄位的規則都過了以後，再用證交所的規則檢查。錯誤一樣會顯示在欄位旁邊。
        fn check(&self, stock: &Stock) -> laravel::Result<()> {
            let tick = stock.tick(&self.price);

            if !(&self.price / &tick).is_integer() {
                invalid!(price => format!("這個價位的價格要是 {tick} 元的倍數。"));
            }

            if self.quantity > 1_000 && self.quantity % 1_000 != 0 {
                invalid!(quantity => "超過 1,000 股時要是 1,000 的倍數，零股請另外下單。");
            }

            Ok(())
        }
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

    /// 檢查委託、算出費用，放進 session 帶回上一頁。
    pub async fn store(Valid(form): Valid<NewOrder>) -> laravel::Result<Redirect> {
        let stock = Stock::find_or_fail(form.stock_id).await?;
        form.check(&stock)?;

        let charges = stock.charges(form.side, &form.price, form.quantity);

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
    route.post("/order-previews", order_previews::store);
}

fn main() -> ExitCode {
    app::configure()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
