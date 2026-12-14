# Day 25｜排程：每天自己去拿股價

[← Day 24](../day24/README.md)｜[課程總覽](../README.md)｜[Day 26 →](../day26/README.md)

> 第四週：結算、排程和測試　·　預計 1 小時

## 今天的目標

- 判斷「現在該不該匯入股價」：證交所下午 4 點以後才公布，週末沒有。
- 用 `#[schedule::tasks]` 每分鐘檢查一次，該匯入的時候才跑 `prices:import`。
- 用 `cache::add` 讓一次沒拿到新股價的匯入，一小時內不要再試。

到昨天為止，股價都是你手動打 `prices:import` 匯入的。今天讓系統自己來。真的從證交所下載是明天的事，今天先讓排程讀練習用的檔案。

## 生活小故事：拿晚報

小美訂了晚報，請阿傑幫忙拿：

- 晚報**下午 4 點**以後才會送到信箱，週末沒有。
- 阿傑不想記「今天拿過了沒」。他每分鐘看一眼桌上：桌上最新的一份是哪天的？現在應該要有哪天的？桌上的比較舊，就去信箱拿。
- 週一下午 3 點看：應該要有的是上週五那份。桌上有了，不用去。
- 有一天送報的遲到，信箱是空的。阿傑在冰箱貼一張便條：「一小時內別再去」。不然他每分鐘跑一趟樓下。
- 便條要貼在冰箱上，不能只記在腦袋裡：明天換小明來幫忙，他看得到冰箱，看不到阿傑的腦袋。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 晚報下午 4 點送到 | `PUBLISHED_AT = time(16, 0, 0, 0)` |
| 現在應該要有哪天的 | `last_weekday_by(PUBLISHED_AT)` |
| 桌上最新的一份 | `prices::latest_date()`：daily_prices 最新的日期 |
| 每分鐘看一眼 | `schedule.command(...).every_minute()` |
| 桌上的比較舊才去拿 | `.when(are_due)` |
| 冰箱上的便條 | `cache::add("prices:import-tried", true, 1.hour())` |
| 冰箱，不是腦袋 | `CACHE_STORE=database`，不是 `memory` |

## 原理

### 1. 今天 `src/` 的變動

第 24 天的題 2 搬進了 `src/`：

- `src/http/handlers/dashboard.rs` 是資產頁，標了 `#[laravel::auth::page(home)]`，網址是 /dashboard。
- 市值變成 `Holding` 的方法 `holding.value()`（`src/models/holding.rs`），跟 trade-system 一樣。
- 登入、註冊完都到資產頁。第 21 天題 2 登入時的 500（「doesn't handle any route」）不會再出現，因為 `src/` 的登入不再指向 `stocks::index`。
- 上面的選單改成「資產、股票、委託」，沒登入時只有「登入、註冊」。
- 第 17 天的 /account 頁拿掉了，資產頁取代它。
- 多了 `database/migrations/0001_01_01_000001_create_cache_table.rs`，題 2 要用。

### 2. 現在應該要有哪天的股價

證交所的檔案只有最近一個交易日，下午 4 點以後通常已經公布。所以「應該要有」的那天是：台北時間已經過了 4 點的最近一個平日。

```rust
fn last_weekday_by(time: Time) -> laravel::Result<Date> {
    let now = laravel::now().in_tz(market::TIMEZONE)?;
    let mut date = now.date();

    // 還沒到 `time`，今天的還沒出來，從昨天開始找。
    if now.time() < time {
        date = date.yesterday()?;
    }

    // 週末沒有開盤，往前找到週五。
    while date.is_weekend() {
        date = date.yesterday()?;
    }

    Ok(date)
}
```

這跟第 18 天的 `next_trade_date` 是同一個形狀，只是往回找：`tomorrow` 換成 `yesterday`。

| 台北時間 | 應該要有 |
| --- | --- |
| 2026-12-14（一）15:59 | 2026-12-11（五） |
| 2026-12-14（一）16:00 | 2026-12-14（一） |
| 2026-12-15（二）10:00 | 2026-12-14（一） |
| 2026-12-19（六）20:00 | 2026-12-18（五） |
| 2026-12-20（日）20:00 | 2026-12-18（五） |
| 2026-12-21（一）09:00 | 2026-12-18（五） |

這張表是我把同一段邏輯換成固定的時間跑出來的。`laravel::now()` 是真的現在，所以題 1 只能看到「你做題目的這一刻」。想測週末、測 15:59 和 16:00，要能把時間撥到那一刻：第 28 天的 `travel_to`。

系統不知道國定假日。假日那天它會以為應該要有股價，每小時去拿一次，直到下一個交易日的檔案出來。

### 3. 該不該匯入：比日期，不記「今天跑過沒」

```rust
let expected = last_weekday_by(PUBLISHED_AT)?;
let stored = prices::latest_date().await?;

stored.is_none_or(|date| date < expected)
```

- `prices::latest_date` 是第 21 天股票列表用過的：daily_prices 最新的日期，一筆都沒有時是 `None`。
- `is_none_or`：`None`（一筆股價都沒有）是 `true`；`Some(date)` 就看 `date < expected`。

不記「今天跑過沒」，是因為跑過不代表拿到了：證交所晚公布、網路斷了、網站那天根本沒開，都會讓「跑過了」騙你。直接看資料庫有沒有那天的股價，錯過的那天下次一定會補。

### 4. 排程：`#[schedule::tasks]`

```rust
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .command("prices:import --file ../data/practice-5.csv")
        .every_minute()
        .when(are_due)
        .without_overlapping()
        .append_output_to("storage/logs/schedule.log");
}
```

- `command`：跑自己的一個指令，就像你在終端機打的那樣。它會開一個**新的行程**來跑：`schedule:list -v` 印出的 Command 欄是 `app prices:import '--file' '../data/practice-5.csv'`。
- `every_minute`：每分鐘都輪到它。
- `when(are_due)`：輪到的時候先問 `are_due`，`true` 才真的跑。傳的是函式本身，不是 `are_due()`。
- `without_overlapping`：上一次還在跑，這一次就跳過。下載可能要好幾秒，萬一卡住，不會疊成好幾個一起匯入。
- `append_output_to`：排程預設把指令印的東西丟掉。練習時接到檔案，才看得到「已匯入……」。

為什麼不寫 `daily_at("16:00")`？

- 排程的時間一律用 UTC 算，`daily_at("16:00")` 是台北的半夜 12 點。
- 4 點那一分鐘網站剛好沒開，那天就錯過了，排程不會補跑錯過的分鐘。
- 證交所晚了 10 分鐘才公布，4 點那次就白跑了。

每分鐘問一次「該不該」，三個問題都沒了：什麼時候開網站，下一分鐘就補上。

排程本身不會自己動。上線的時候在主機設一行 cron，每分鐘叫一次 `schedule:run`：

```cron
* * * * * cd /path/to/app && ./app schedule:run >> /dev/null 2>&1
```

練習時用 `schedule:run` 跑一次，或用 `schedule:work` 讓它每分鐘自己跑，按 Ctrl+C 停。

### 5. 一小時內不要再試：`cache::add`

只看日期還不夠。證交所的檔案還是舊的那天（例如晚公布），匯入完最新的日期沒變，下一分鐘 `are_due` 又是 `true`，於是每分鐘都下載一次。

```rust
async fn are_due() -> laravel::Result<bool> {
    let expected = last_weekday_by(PUBLISHED_AT)?;
    let stored = prices::latest_date().await?;

    Ok(stored.is_none_or(|date| date < expected) && cache::add("prices:import-tried", true, 1.hour()).await?)
}
```

- `cache::add`：這個 key 還不存在才存進去，回傳 `true`；已經有了就回傳 `false`。檢查和存是一起做的，兩個行程同時問，只有一個拿到 `true`。
- 存一小時：這一小時內 `are_due` 都是 `false`，一小時後便條過期，再試一次。
- `&&` 左邊是 `false` 就不會跑右邊。資料庫已經是新的，就不會去貼便條，也不會佔掉這一小時。

### 6. 便條要貼在大家看得到的地方：`CACHE_STORE=database`

每次 `schedule:run` 都是新的行程。快取如果存在行程的記憶體裡（沒設 `CACHE_STORE` 時的 `memory`），這個行程一結束便條就不見了，下一分鐘的行程看不到它。

所以題 2 要把快取存進資料庫：

1. `.env` 加一行 `CACHE_STORE=database`。
2. 跑 `cargo run --bin q2 -- migrate`，建 `cache` 和 `cache_locks` 兩張表。這個 migration 只有一行：

```rust
laravel::cache::tables!();
```

`without_overlapping` 的鎖也存在同一個地方，`memory` 一樣看不到別的行程的鎖。`schedule:list` 會提醒你（見「常見錯誤」）。

第 17 天登入失敗的次數（`rate_limit`）也存在快取裡，改成 `database` 以後，它也搬進資料庫了。

## 對照 trade-system

`src/console/mod.rs` 排了兩個匯入，台股一個、美股一個：

```rust
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    // Checked every minute, so a site started after it missed a day's prices catches up at once.
    schedule
        .command("prices:import")
        .every_minute()
        .when(prices::are_due)
        .without_overlapping();

    // Massive allows five requests a minute, which the import paces itself to, so it may run for minutes.
    schedule
        .command("us-prices:import")
        .every_minute()
        .when(us_prices::are_due)
        .without_overlapping();
}
```

`prices:import` 後面沒有 `--file`：它從證交所下載，就是明天要做的。`inspire` 是新專案附的範例指令，每小時印一句名言。

`src/actions/prices.rs` 的 `are_due` 跟題 2 一樣，只是多了市場：

```rust
/// Whether an import could bring newer prices: the stored ones are older than the last weekday whose file should be
/// out by now, and no import was tried in the past hour. Holidays look like trading days here, so during one this
/// tries once an hour until the next trading day's file comes out.
pub async fn are_due() -> laravel::Result<bool> {
    let expected = Market::Tw.last_weekday_by(PUBLISHED_AT)?;
    let stored = latest_date(Market::Tw).await?;

    Ok(stored.is_none_or(|date| date < expected) && cache::add("prices:import-tried", true, 1.hour()).await?)
}
```

`last_weekday_by` 是 `Market` 的方法（`src/models/stock.rs`），用的是那個市場的時區，美股就用紐約時間：

```rust
    /// The last weekday that has reached `time` on the exchange's clock, such as the last one whose prices are out.
    pub fn last_weekday_by(self, time: Time) -> laravel::Result<Date> {
        let now = laravel::now().in_tz(self.timezone())?;
        let mut date = now.date();

        if now.time() < time {
            date = date.yesterday()?;
        }

        while date.is_weekend() {
            date = date.yesterday()?;
        }

        Ok(date)
    }
```

trade-system 的 `.env.example` 本來就是 `CACHE_STORE=database`，也沒有 `append_output_to`：在主機上它看 log，不看終端機。

## 常見錯誤

### 快取還是 `memory`

沒在 `.env` 加 `CACHE_STORE=database`，`schedule:list` 第一行會印：

```text
Cache store `memory` keeps its locks in one process, so `without_overlapping` and `on_one_runner` can't see the other runs of the scheduler. Set `CACHE_STORE=database`, or call `use_cache` with a shared store.
```

`schedule:run` 不會提醒，而且 `cache::add` 每次都回傳 `true`。資料庫的股價比應該有的舊時，連跑三次 `schedule:run`，schedule.log 就有三行：

```text
已匯入 2026-12-07 的股價，結算了 0 筆委託
已匯入 2026-12-07 的股價，結算了 0 筆委託
已匯入 2026-12-07 的股價，結算了 0 筆委託
```

換成 `database` 以後，第二次起就不會再跑，直到一小時後。

### 沒有 storage/logs 資料夾

`append_output_to` 不會幫你建資料夾。`schedule:run` 印出：

```text
prices:import --file ../data/practice-5.csv failed  1.4ms
can't open the output file `./storage/logs/schedule.log`: No such file or directory (os error 2)
```

更麻煩的是：`are_due` 已經回傳 `true`，便條貼上去了。建好資料夾再跑，這一小時內它都不會再試。練習時可以用 `cargo run --bin q2 -- cache:clear` 撕掉便條，它印出 ``Cache store `database` cleared.``。上線時不要這樣做，它會清掉整個快取。

### `.when(are_due())`

多了 `()`，傳進去的是「呼叫完的結果」（一個還沒跑的 future），不是函式：

```text
error[E0277]: the trait bound `impl Future<Output = Result<bool, Error>>: Callback<_>` is not satisfied
   --> src/main.rs:27:19
    |
 27 |             .when(are_due())
    |              ---- ^^^^^^^^^ the trait `laravel::container::Callback<_>` is not implemented for `impl std::future::Future<Output = Result<bool, laravel::Error>>`
    |              |
    |              required by a bound introduced by this call
```

排程每分鐘都要重新問一次，所以要給它函式，讓它自己呼叫。

### 排程寫在 `src/bin/` 卻找不到

少了 `services.discover(env!("CARGO_CRATE_NAME"))`，`schedule:list` 只印：

```text
No scheduled tasks found.
```

跟第 12 天的 `#[command]` 一樣，`services.discover` 也會找 `#[schedule::tasks]`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1 -- prices:due` | `cargo run --example q1 -- prices:due` |
| 題 2 | `cargo run --bin q2 -- schedule:list`、`schedule:run` | `cargo run --example q2 -- schedule:run` |

你的資料庫裡最新的股價是 2026-12-17（第 23、24 天用 `--date` 假裝出來的）。`expected` 要到 2026-12-18（五）下午 4 點才會比它新，所以：

- 在那之前做題目，會看到「不用匯入」，`schedule:run` 什麼都不做。
- 在那之後做，會看到「該匯入了」，`schedule:run` 會去匯入。

下面兩種我都跑了。第二種是另外開一個只有 2026-12-07 以前股價的資料庫跑的。

### 題 1：什麼時候該匯入

資料庫最新是 2026-12-17：

```text
台北現在：2026-12-14 16:24（週一）
證交所應該已經公布：2026-12-14（週一）的股價
資料庫最新的股價：2026-12-17
不用匯入。
```

資料庫最新是 2026-12-07：

```text
台北現在：2026-12-14 16:25（週一）
證交所應該已經公布：2026-12-14（週一）的股價
資料庫最新的股價：2026-12-07
該匯入了。
```

### 題 2：排程

先準備：

1. `.env` 加一行 `CACHE_STORE=database`。
2. `cargo run --bin q2 -- migrate`，印出 ``Migrating `0001_01_01_000001_create_cache_table`...`` 和 `1 migration ran.`。
3. 建資料夾 `day25/storage/logs`（`mkdir -p storage/logs`；Windows：`mkdir storage\logs`）。

`schedule:list`：

```text
Task                                         Schedule   Next run (UTC)
prices:import --file ../data/practice-5.csv  * * * * *  2026-12-14 08:26:00
```

不用匯入的時候，`schedule:run` 什麼都不印，cache 表也是空的。

該匯入的時候，第一次 `schedule:run`：

```text
prices:import --file ../data/practice-5.csv  38.9ms
```

`storage/logs/schedule.log`：

```text
已匯入 2026-12-07 的股價，結算了 0 筆委託
```

practice-5.csv 是 2026-12-07 的舊檔案，匯入完最新的還是不夠新，`are_due` 的第一半仍然是 `true`。但 cache 表多了便條（`key` 前面的 `laravel_cache_` 是 Laravel 自動加的前綴）：

```text
key                                expiration
laravel_cache_prices:import-tried  2026-12-14 09:25:32.106330
```

過期時間是 UTC，台北時間 17:25。這一小時內再跑 `schedule:run`，什麼都不印，schedule.log 也不會多一行。這就是要的結果：明天換成真的下載，證交所晚公布的那天，它一小時才去問一次。

`schedule:work` 會一直跑，每分鐘開頭跑一次 `schedule:run`：

```text
Running scheduled tasks every minute. Press Ctrl+C to stop.
prices:import --file ../data/practice-5.csv  41.2ms
```

## 小結

- 「應該要有」的股價：台北時間過了下午 4 點的最近一個平日。
- 比資料庫最新的日期，不記「今天跑過沒」，錯過的那天下次一定補上。
- 排程每分鐘檢查一次，`.when(are_due)` 決定要不要真的跑；`without_overlapping` 不讓兩次疊在一起。
- `cache::add` 是一張一小時的便條，要存在大家看得到的快取：`CACHE_STORE=database`。
- 上線時一行 cron 每分鐘叫 `schedule:run`；練習時用 `schedule:run` 或 `schedule:work`。

## 延伸閱讀

- Laravel for Rust 文件：`docs/scheduling.md`（Defining schedules、Scheduling commands and programs、Running the scheduler、Additional constraints、Timezones、Preventing overlap、Task output）、`docs/cache.md`（The database store、Storing items）
