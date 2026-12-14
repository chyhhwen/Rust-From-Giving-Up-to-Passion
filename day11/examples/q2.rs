//! Day 11 題 2 參考解答
//!
//! 執行：cargo run --example q2，然後打開 http://127.0.0.1:8000/dates

use std::process::ExitCode;

use app::market;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::view::View;

/// 模板的過濾器：`2026-12-02` → `115/12/02`。讀不懂的文字原樣顯示。
fn minguo(text: String) -> String {
    let Ok(date) = text.parse::<Date>() else {
        return text;
    };

    format!("{}/{:02}/{:02}", date.year() - 1911, date.month(), date.day())
}

async fn show() -> laravel::Result<View> {
    let dates: Vec<Date> = ["2026-12-01", "2026-12-02", "2026-12-03", "2026-12-04", "2026-12-07"]
        .into_iter()
        .map(|text| text.parse())
        .collect::<Result<_, _>>()?;

    Ok(view(
        "dates",
        data! { today => market::today()?, dates, starting_cash => market::STARTING_CASH },
    ))
}

fn routes(route: &mut Router) {
    route.get("/dates", show);
}

fn main() -> ExitCode {
    app::configure()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .with_views(|views, _| {
            views.minijinja(|environment| {
                environment.add_filter("minguo", minguo);
            });
        })
        .run()
}
