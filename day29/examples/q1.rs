//! Day 29 題 1 參考解答
//!
//! 執行：cargo run --example q1 -- prices:limits 2603

use std::process::ExitCode;

mod limits {
    use app::models::{DailyPrice, Stock, StockKind};
    use laravel::console::{Console, command};
    use laravel::numeric::Decimal;
    use laravel::time::civil::Date;

    /// 漲停價：收盤價的 1.1 倍，往下對齊到那個價位的升降單位。
    fn limit_up(kind: StockKind, close: &Decimal) -> Decimal {
        let raw = close * Decimal::from(11) / Decimal::from(10);
        let tick = kind.tick(&raw);
        // 正數的 to_i64 會把小數捨去，就是往下對齊。
        let steps = (&raw / &tick).to_i64().expect("價格放得進 i64");

        (tick * Decimal::from(steps)).with_scale(2)
    }

    /// 跌停價：收盤價的 0.9 倍，往上對齊到那個價位的升降單位。
    fn limit_down(kind: StockKind, close: &Decimal) -> Decimal {
        let raw = close * Decimal::from(9) / Decimal::from(10);
        let tick = kind.tick(&raw);
        let ratio = &raw / &tick;
        let mut steps = ratio.to_i64().expect("價格放得進 i64");

        // 剛好在一格上就不動，不在格子上就往上一格。
        if !ratio.is_integer() {
            steps += 1;
        }

        (tick * Decimal::from(steps)).with_scale(2)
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
