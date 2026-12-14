mod import_prices;

use laravel::schedule::{self, Schedule};

use crate::actions::prices;

/// 每天自己去證交所拿股價。（第 25、26 天）
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // 每分鐘檢查一次，網站晚開也能馬上補上錯過的那天。
    schedule
        .command("prices:import")
        .every_minute()
        .when(prices::are_due)
        .without_overlapping()
        // 排程預設把輸出丟掉，寫到檔案才看得到；storage/logs 資料夾要先建好。
        .append_output_to("storage/logs/schedule.log");
}
