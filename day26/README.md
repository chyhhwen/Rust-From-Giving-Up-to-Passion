# Day 26｜HTTP client：從證交所下載股價

[← Day 25](../day25/README.md)｜[課程總覽](../README.md)｜[Day 27 →](../day27/README.md)

> 第四週：結算、排程和測試　·　預計 1 小時

## 今天的目標

- 用 `laravel::http::client` 下載證交所的收盤資料。
- 設定等多久（timeout）、失敗再試幾次（retry），把 404、500 當成失敗（`ensure_successful`）。
- `prices:import` 不給 `--file` 就下載，第 25 天的排程拿掉 `--file`，股價真的會自己進來。

## 生活小故事：打電話訂便當

阿傑每天中午打電話跟便當店訂便當：

- 響了 30 秒沒人接，就掛掉，不要一直等。
- 沒接到就隔一下再打，最多打 3 次。3 次都沒接，跟大家說今天訂不到。
- 接起來的是「您撥的號碼是空號」，那不叫訂到了。
- 接起來的是老闆，但他說「今天公休」：電話是通的，便當還是沒有。這要聽完才知道。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 打電話 | `client::get(SOURCE)` |
| 響 30 秒沒人接就掛 | `.timeout(30.seconds())` |
| 隔一下再打，最多 3 次 | `.retry(3, 1.seconds())` |
| 空號不算訂到 | `.ensure_successful()`：404、500 是錯誤 |
| 老闆說今天公休 | 回了 200，內容卻不是股價：`股價檔裡沒有股票` |

## 原理

### 1. 今天 `src/` 的變動

第 25 天的題 1、題 2 搬進了 `src/`：

- `market::last_weekday_by` 在 `src/market.rs`。
- `prices::are_due` 在 `src/actions/prices.rs`，用的是第 21 天就有的 `prices::latest_date`。
- `.env.example` 多了 `CACHE_STORE=database`，`storage/logs/` 資料夾也建好了。

排程還沒搬進 `src/`：今天的題 2 會寫一個不用 `--file` 的版本，明天再搬。

### 2. 下載

```rust
/// 證交所的上市個股日成交資訊，只有最近一個交易日。
pub const SOURCE: &str = "https://www.twse.com.tw/exchangeReport/STOCK_DAY_ALL?response=open_data";

pub async fn download() -> laravel::Result<String> {
    let response = client::get(SOURCE)
        .timeout(30.seconds())
        .retry(3, 1.seconds())
        .ensure_successful()
        .await?;

    Ok(response.text().into_owned())
}
```

- `client::get(SOURCE)` 準備一個 GET 請求，`.await` 才真的送出去，而且會把整個回應讀完。
- 檔案的格式就是第 7 天開始用的那個：`日期,證券代號,證券名稱,成交股數,成交金額,……`。練習檔本來就照它的格式編的，所以第 14 天的 `prices::import` 不用改。
- `response.text()` 是 `Cow<str>`：可能是借來的 `&str`，也可能是自己的 `String`。要回傳 `String`，用 `.into_owned()`。

### 3. 等多久：`timeout`

不設的話，一個請求最多等 30 秒。這裡寫出來是讓讀程式的人知道：證交所 30 秒沒回完，就當這次失敗。

`timeout` 是**每一次**的上限。下面加了 `retry`，最壞的情況是 30 秒 × 3 次，加上中間的等待。我用一個 40 秒才回應的假伺服器試，`prices:download` 跑了 1 分 32 秒才放棄：

```text
the HTTP request to http://127.0.0.1:8765/slow failed: operation timed out
```

排程那邊有 `without_overlapping`，這 1 分半鐘裡下一分鐘的排程不會再疊一個上去。

### 4. 再試：`retry`

`.retry(3, 1.seconds())`：一共試 3 次（不是再多試 3 次），每次失敗後等 1 秒。連不上、逾時、回 4xx 或 5xx 都會再試。

證交所偶爾會有一次連不上，隔一秒再試多半就好了。我用一個前兩次回 500、第三次才給檔案的假伺服器試，`prices:download` 花了 2 秒，最後是成功的。

再試只適合「做幾次結果都一樣」的請求。下載檔案是，下單不是：送兩次就是兩筆委託。

### 5. 失敗就是失敗：`ensure_successful`

HTTP 回 404、500 時，`.await?` 預設不會失敗，它拿到了一個回應，只是狀態碼不是 2xx。`ensure_successful` 把非 2xx 變成錯誤：

```text
the HTTP request to http://127.0.0.1:8765/500 returned 500 Internal Server Error: <html>Internal Server Error</html>
```

錯誤訊息會帶網址和回應的開頭，看 log 就知道是哪裡、回了什麼。

`ensure_successful` 擋不住的是「回 200，內容卻不是股價」，例如系統維護的公告頁。CSV 讀第一行當標題，後面沒有任何一列，`prices::import` 會說：

```text
股價檔裡沒有股票
```

這行錯誤是第 14 天寫的檢查。它讓匯入停下來，而不是把空的股價存進去、讓所有委託都「沒有成交」。

### 6. 沒給 `--file` 就下載

```rust
let csv = match &file {
    Some(path) => tokio::fs::read_to_string(path)
        .await
        .with_context(|| format!("讀不到 {}", path.display()))?,
    None => download().await?,
};
```

`--file` 還留著：練習、沒網路的時候，一樣可以讀檔案。排程拿掉 `--file`，就是每天去證交所拿：

```rust
schedule
    .command("prices:import")
    .every_minute()
    .when(prices::are_due)
    .without_overlapping()
    .append_output_to("storage/logs/schedule.log");
```

排程開新行程跑 `prices:import`，下載失敗時 `schedule:run` 印出：

```text
prices:import failed  2.04s
the process exited with status 1
```

`storage/logs/schedule.log` 裡是真正的原因（上面那行 `the HTTP request to … returned 500 …`）。`are_due` 已經貼了一小時的便條（第 25 天），一小時後才會再試。

### 7. 資料是證交所的

股價是證交所公布的，不是你的。政府機關的開放資料多半用《政府資料開放授權條款》，可以免費使用，但要標示出處。證交所網站有它自己的使用規定，我寫這一課的機器連不到證交所的網站，沒辦法替你確認是哪一份條款、寫了什麼。把網站給別人用之前，打開證交所網站上的使用規定看一次，並在頁面上寫「資料來源：臺灣證券交易所」。

## 對照 trade-system

trade-system 沒有 `--file`，`prices::import` 自己下載（`src/actions/prices.rs`）：

```rust
/// Saves the latest closing prices and returns the day they're for.
pub async fn import() -> laravel::Result<Date> {
    let response = client::get(SOURCE)
        .timeout(30.seconds())
        .retry(3, 1.seconds())
        .ensure_successful()
        .await?;

    let mut quotes = Vec::new();

    for quote in csv::Reader::from_reader(response.text().as_bytes()).deserialize::<Quote>() {
```

它直接讀 `response.text().as_bytes()`，不用 `.into_owned()`：`response` 還活著，借一下就好。我們把下載拆成 `download()`，是為了讓 `--file` 和下載共用同一個 `import(csv, date)`，而且明天的測試可以不碰網路。

`SOURCE` 上面的註解說明為什麼用這個網址：

```rust
/// The exchange's open data file. It holds one day, which is a day fresher here than on openapi.twse.com.tw.
const SOURCE: &str = "https://www.twse.com.tw/exchangeReport/STOCK_DAY_ALL?response=open_data";
```

`src/console/import_prices.rs` 因此很短：

```rust
/// Import the latest closing prices and settle the orders waiting for them
#[command("prices:import")]
async fn import_prices(console: &mut Console) -> laravel::Result<()> {
    let date = prices::import().await?;
    let settled = orders::follow_session(date).await? + orders::settle(Market::Tw, date).await?;

    console.success(format!("已匯入 {date} 的股價，結算了 {settled} 筆委託"));

    Ok(())
}
```

`follow_session` 是用盤中行情撮合，不在這門課的範圍。

## 常見錯誤

### `Ok(response.text())`

```text
error[E0308]: mismatched types
  --> src/main.rs:28:12
   |
28 |         Ok(response.text())
   |         -- ^^^^^^^^^^^^^^^ expected `String`, found `Cow<'_, str>`
   |         |
   |         arguments to this enum variant are incorrect
```

編譯器建議 `.to_string()`，也可以。`.into_owned()` 在 `Cow` 本來就擁有 `String` 時不會再複製一份。

### `retry` 和 `ensure_successful` 都沒寫

不會有錯誤訊息。證交所回 404 時，`download` 回傳的是錯誤頁的文字。我用一個回 404、內容是 `Not Found` 的假伺服器試，`prices:download` 印出：

```text
下載了 9 個位元組
檔案裡沒有股價
```

`prices:import` 則是 `股價檔裡沒有股票`，還好有第 14 天的檢查。只寫 `retry` 不寫 `ensure_successful` 的話，`retry` 試完 3 次也會把 500 變成錯誤，但不要靠它：兩個意思不一樣，都寫出來。

### 這台機器連不到證交所

`prices:download` 試了 3 次以後印出 `the HTTP request to https://www.twse.com.tw/exchangeReport/STOCK_DAY_ALL failed: …`，後面是連線失敗的原因。這不是程式的問題：那台機器的網路連不到 www.twse.com.tw，例如公司網路擋掉了。換一台機器，或先用 `--file` 讀檔案。我寫這一課的機器就是這樣（見下面的「題目」）。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1 -- prices:download` | `cargo run --example q1 -- prices:download` |
| 題 2 | `cargo run --bin q2 -- prices:import`、`schedule:run` | `cargo run --example q2 -- prices:import` |

我寫這一課的機器連不到證交所，所以下面的輸出是把 `SOURCE` 換成本機的假伺服器跑的。假伺服器回的是 `practice-5.csv`。你連的是真的證交所，日期是最近一個交易日，列數也多很多，形狀一樣。

### 題 1：從證交所下載

正常：

```text
下載了 895 個位元組
檔案裡是 2026-12-07 的股價，共 10 列，其中 8 支是我們交易的股票
```

10 列裡的 00999B（債券 ETF）和 9105（存託憑證）是 `StockKind::from_code` 不收的，所以是 8 支。

| 假伺服器 | 結果 | 花的時間 |
| --- | --- | --- |
| 回 404 | `the HTTP request to http://127.0.0.1:8765/404 returned 404 Not Found: Not Found` | 2 秒（試 3 次） |
| 回 500 | `the HTTP request to http://127.0.0.1:8765/500 returned 500 Internal Server Error: <html>Internal Server Error</html>` | 2 秒 |
| 前兩次 500，第三次正常 | 跟正常一樣 | 2 秒 |
| 回 200，內容是維護公告 | `下載了 41 個位元組`、`檔案裡沒有股價` | 不到 0.1 秒 |
| 40 秒才回 | `the HTTP request to http://127.0.0.1:8765/slow failed: operation timed out` | 1 分 32 秒 |

### 題 2：沒給檔案就下載

> ⚠️ 不給 `--file` 跑 `prices:import`，會把**真的**股價存進你的練習資料庫：練習檔裡的公司（例如 2301 小島半導體）會被換成證交所的名稱，股價變成真的，等著的委託也會照真的股價撮合。想留著練習的資料，先備份：`mysqldump -u root passion > passion-day25.sql`。

給檔案，跟以前一樣：

```text
已匯入 2026-12-07 的股價，結算了 0 筆委託
```

不給檔案，下載成功（假伺服器）：

```text
已匯入 2026-12-07 的股價，結算了 0 筆委託
```

下載回來是維護公告：

```text
股價檔裡沒有股票
```

`schedule:run`（資料庫的股價比應該有的舊時才會跑，第 25 天）：

```text
prices:import  56.1ms
```

## 小結

- `client::get(url).await` 送出請求、讀完整個回應；`response.text()` 是內容。
- `timeout` 是每一次的上限，`retry(3, …)` 是一共 3 次。
- `ensure_successful` 讓 404、500 變成錯誤；回 200 但內容不對，要靠自己的檢查。
- 只對「做幾次都一樣」的請求再試。
- `--file` 留著給練習和沒網路的時候；排程拿掉它，每天去證交所拿。

## 延伸閱讀

- Laravel for Rust 文件：`docs/http-client.md`（Making requests、Responses、Timeouts、Retries、Error handling）
