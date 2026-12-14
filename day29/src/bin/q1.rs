//! Day 29 題 1：漲停價和跌停價
//!
//! 執行你的練習：cargo run --bin q1 -- prices:limits 2603 --date 2026-12-01
//! 參考解答：examples/q1.rs（cargo run --example q1 -- prices:limits 2603 --date 2026-12-01）
//!
//! 指令已經寫好了，完成 limit_up 和 limit_down：
//!   1. limit_up：收盤價 × 11 ÷ 10，再往下對齊到那個價位的升降單位（kind.tick(&價格)）。
//!   2. limit_down：收盤價 × 9 ÷ 10，再往上對齊；剛好在格子上就不動。
//!   3. 對答案：2603 在 2026-12-01 收 49.70，漲停 54.60，隔天鎖漲停；
//!      6201 收 8.83，跌停 7.95，隔天鎖跌停。
//! 提示：(&價格 / &tick) 是「幾格」，to_i64() 把小數捨去，is_integer() 看是不是剛好整數格；
//!       最後 .with_scale(2)，印出來才會是 54.60 而不是 54.6。
//!       Decimal 不能乘 1.1（那是 f64），寫成 close * Decimal::from(11) / Decimal::from(10)。

#![allow(unused_variables, unused_imports, dead_code, unreachable_code, unused_mut)]

use std::process::ExitCode;

mod limits {
    use app::models::{DailyPrice, Stock, StockKind};
    use laravel::console::{Console, command};
    use laravel::numeric::Decimal;
    use laravel::time::civil::Date;

    /// 漲停價：收盤價的 1.1 倍，往下對齊到那個價位的升降單位。
    fn limit_up(kind: StockKind, close: &Decimal) -> Decimal {
        todo!()
    }

    /// 跌停價：收盤價的 0.9 倍，往上對齊到那個價位的升降單位。
    fn limit_down(kind: StockKind, close: &Decimal) -> Decimal {
        todo!()
    }

    /// 用某天的收盤價算出下一個交易日的漲停價和跌停價
    #[command("prices:limits")]
    async fn limits(
        /// 股票代號，例如 2603
        code: String,
        /// 用這天的收盤價（例如 2026-12-01），不給就用最新的
        #[arg(long)]
        date: Option<Date>,
        console: &mut Console,
    ) -> laravel::Result<()> {
        let Some(stock) = Stock::query().filter(Stock::code.eq(&code)).first().await? else {
            console.error(format!("找不到 {code}"));
            return Ok(());
        };

        let mut query = DailyPrice::query()
            .filter(DailyPrice::stock_id.eq(stock.id))
            .order_by(DailyPrice::date.desc());

        if let Some(date) = date {
            query = query.filter(DailyPrice::date.le(date));
        }

        let Some(day) = query.first().await? else {
            console.error(format!("{code} 還沒有股價"));
            return Ok(());
        };

        let up = limit_up(stock.kind, &day.close);
        let down = limit_down(stock.kind, &day.close);

        console.line(format!("{} {} {} 收 {}", stock.code, stock.name, day.date, day.close));
        console.line(format!("下一個交易日：漲停 {up}、跌停 {down}"));

        // 下一天的股價已經有了，就對一下答案。
        let next = DailyPrice::query()
            .filter(DailyPrice::stock_id.eq(stock.id))
            .filter(DailyPrice::date.gt(day.date))
            .order_by(DailyPrice::date.asc())
            .first()
            .await?;

        if let Some(next) = next {
            let note = if next.high > up || next.low < down {
                "超出範圍，算錯了？"
            } else if next.is_locked_up() && next.close == up {
                "鎖漲停"
            } else if next.is_locked_down() && next.close == down {
                "鎖跌停"
            } else {
                "在範圍內"
            };

            console.line(format!("{} 最高 {}、最低 {}：{note}", next.date, next.high, next.low));
        }

        Ok(())
    }
}

fn main() -> ExitCode {
    app::configure()
        .with_services(|services| {
            services.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
}
