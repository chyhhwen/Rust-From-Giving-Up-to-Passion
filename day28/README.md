# Day 28｜把時鐘撥快，請一個假的證交所

[← Day 27](../day27/README.md)｜[課程總覽](../README.md)｜[Day 29 →](../day29/README.md)

> 第四週：結算、排程和測試　·　預計 1 小時

## 今天的目標

- 用 `app.travel_to(...)` 和 `app.travel(...)` 把測試裡的時鐘撥到想要的那一刻：8:59 和 9:00、週五和週末、15:59 和 16:00。
- 用 `client::fake()` 請一個假的證交所：想要它回股價、回 500、回維護頁都可以，而且不連網路。
- 把第 6 天和第 25 天說「要等第 28 天」的邊界，真的寫成測試。

## 生活小故事：彩排

早餐店要試兩件事，小美不想等到真的那一天：

- 「9 點以後點的單算明天」：阿傑不用等到 9 點，他把店裡的**掛鐘撥到 8:59**，點一份；再撥到 9:00，再點一份，看兩張單子的日期對不對。
- 「供應商沒接電話要打三次」：真的打給供應商太打擾人。小美請朋友**扮供應商**，事先說好「這次你就說沒貨」，然後數阿傑打了幾通。
- 扮供應商的朋友只認一個號碼。阿傑撥錯號碼，朋友不會假裝接，會直接說「打錯了」，不會讓電話打到外面去。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 把掛鐘撥到 8:59 | `app.travel_to(taipei(2026, 12, 2, 8, 59)?)` |
| 再過一小時 | `app.travel(1.hour())` |
| 朋友扮供應商 | `client::fake().with(prices::SOURCE, CSV)` |
| 說好這次說沒貨 | `.with(prices::SOURCE, 500)` |
| 數打了幾通 | `http.assert_sent_count(3)` |
| 撥錯號碼就說打錯了 | `.prevent_stray_requests()` |

## 原理

### 1. 今天 `src/` 的變動

`src/` 跟第 27 天一樣，只改了開頭的說明。第 27 天的兩個參考解答搬進了 `tests/`：

- `tests/http.rs`：網站的測試（首頁、註冊、要登入的頁面、資產頁）。
- `tests/settlement.rs`：結算的測試。

`cargo test` 會連它們一起跑。今天的練習是 `tests/q1.rs`、`tests/q2.rs`。

### 2. 程式要問 `laravel::now()`，測試才撥得動

第 6 天說過，trade-system 直接呼叫 `laravel::now()`。我們的 `Order::next_trade_date`、`market::today`、`market::last_weekday_by` 也都是：

```rust
pub fn next_trade_date() -> laravel::Result<Date> {
    let now = laravel::now().in_tz(market::TIMEZONE)?;
    let mut date = now.date();

    if now.time() >= market::OPENS_AT {
        date = date.tomorrow()?;
    }
```

`laravel::now()` 平常就是現在；在測試裡，它看的是**這個測試自己的時鐘**。把那個時鐘撥走，程式就以為現在是那一刻。如果程式裡寫的是 `ZonedDateTime::now()` 或 `SystemTime::now()`，測試就撥不動了。

### 3. `travel_to` 和 `travel`

```rust
/// 台北時間的某一刻。
fn taipei(year: i16, month: i8, day: i8, hour: i8, minute: i8) -> laravel::Result<ZonedDateTime> {
    Ok(date(year, month, day).at(hour, minute, 0, 0).in_tz(market::TIMEZONE)?)
}
```

- `date(2026, 12, 2).at(8, 59, 0, 0)` 只是「12 月 2 日 8:59」，沒說是哪裡的 8:59。`.in_tz("Asia/Taipei")` 才把它變成世界上確定的一刻。
- `app.travel_to(某一刻)`：時鐘跳到那一刻，然後**停住**。測試跑多久，`laravel::now()` 都是那一刻。
- `app.travel(1.hour())`：從現在的位置往後撥。`1.hour()`、`30.minutes()`、`2.days()` 都可以。
- 每個測試有自己的時鐘，同時跑的測試不會互相撥到。

快取也看這個時鐘。第 25 天的 `are_due` 用 `cache::add` 記住「一小時內試過了」，撥一小時以後，那筆快取就過期了：

```rust
    app.travel_to(taipei(2026, 12, 7, 17, 0)?);
    assert!(prices::are_due().await?);
    assert!(!prices::are_due().await?);

    // 一小時後再試一次。
    app.travel(1.hour());
    assert!(prices::are_due().await?);
```

`src/testing.rs` 把測試的快取設成 `memory`，我試過，記憶體快取的過期時間也看測試的時鐘。

### 4. `client::fake()`：假的證交所

```rust
let http = client::fake().with(prices::SOURCE, CSV).prevent_stray_requests();
```

- `client::fake()`：從這行開始，這個測試用 `laravel::http::client` 送出的請求都不會上網。
- `.with(網址, 回應)`：打到這個網址，就回這個回應。回應可以是字串（當成 200 的內容），也可以是狀態碼（`500`）。網址可以用 `*`，例如 `"www.twse.com.tw/*"`。
- `.prevent_stray_requests()`：沒對上任何一個 `.with` 的請求，直接當成錯誤。沒有這行的話，沒對上的請求會拿到一個空的 200，錯不容易發現。
- `http.assert_sent_count(3)`：一共送出幾個請求。第 26 天的 `retry(3, 1.seconds())` 遇到 500 會試 3 次；在假的證交所底下，重試**不會真的等 1 秒**，所以測試還是很快。
- `http` 這個變數要留著，直到測試結束。它一被丟掉，請求就恢復上網（見「常見錯誤」）。

### 5. 測指令：`app.command(...)`

`prices:import` 是指令，不是網頁，用 `app.command` 跑：

```rust
app.command("prices:import")
    .await
    .assert_successful()
    .assert_error_output_contains("已匯入 2026-12-02 的股價，結算了 1 筆委託");
```

- `.assert_successful()`：結束碼是 0；`.assert_failed()`：不是 0。
- `console.success(...)` 和錯誤訊息都印在 **stderr**，所以用 `assert_error_output_contains`。印在 stdout 的才用 `assert_output_contains`。

## 對照 trade-system

`tests/prices.rs` 也是這樣請假的證交所，只是網址用 `*`，股價檔用一個函式組出來：

```rust
fn price_file(rows: &[&str]) -> String {
    let header = "日期,證券代號,證券名稱,成交股數,成交金額,開盤價,最高價,最低價,收盤價,漲跌價差,成交筆數";

    format!("{header}\r\n{}\r\n", rows.join("\r\n"))
}

#[laravel::test]
async fn prices_are_imported(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("www.twse.com.tw/*", price_file(&[ETF, UNTRADED, TSMC, TDR]));

    app.command("prices:import")
        .await
        .assert_successful()
        .assert_error_output_contains("2026-12-02");
```

撥時鐘的例子在美股的測試 `tests/us_stocks.rs`。它的小函式跟我們的 `taipei` 幾乎一樣，只是換成紐約，最後多一個 `.timestamp()`：

```rust
fn new_york(day: i8, hour: i8, minute: i8) -> laravel::Result<Timestamp> {
    Ok(date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz("America/New_York")?
        .timestamp())
}
```

```rust
    app.travel_to(new_york(9, 19, 59)?);
    assert!(!us_prices::are_due().await?);

    app.travel_to(new_york(9, 20, 0)?);
    assert!(us_prices::are_due().await?);
```

`travel_to` 收 `ZonedDateTime` 也收 `Timestamp`，兩種寫法都可以。美股是未來的章節，第 30 天會提到。

## 常見錯誤

### 沒有時區

```rust
app.travel_to(date(2026, 12, 2).at(8, 59, 0, 0));
```

```text
error[E0277]: the trait bound `laravel::time::Timestamp: From<laravel::time::civil::DateTime>` is not satisfied
     |
   7 |     app.travel_to(date(2026, 12, 2).at(8, 59, 0, 0));
     |         --------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `From<laravel::time::civil::DateTime>` is not implemented for `laravel::time::Timestamp`
```

編譯器下面的建議是把 `.at(...)` 拿掉，不要照做，那樣會變成 12 月 2 日 0:00。要補的是 `.in_tz(market::TIMEZONE)?`。

### 時區寫錯

寫成 `.in_tz("UTC")?`，會編譯，但測試失敗：

```text
assertion `left == right` failed
  left: 2026-12-03
 right: 2026-12-02
```

UTC 的 8:59 是台北的 16:59，已經過了 9 點，所以是隔天。這就是第 6 天說的「編譯器抓不到、只能靠邊界的測試」那種錯。

### 網址沒對上

`.with` 的網址少了 `?response=open_data`：

```text
expected exit code 0
exit code: 1
stdout:
stderr:
no fake matches the request GET https://www.twse.com.tw/exchangeReport/STOCK_DAY_ALL?response=open_data, and stray requests are prevented: fake it with `with`, or allow it to reach the network with `allow_stray_requests`
```

多虧 `prevent_stray_requests()`，訊息直接告訴你請求打去哪裡。直接用 `prices::SOURCE`，或寫 `"www.twse.com.tw/*"`。

### 把假的證交所丟掉了

```rust
let _ = client::fake().with(prices::SOURCE, 500).prevent_stray_requests();
```

`let _ =` 會**馬上**丟掉它，請求就真的上網了。我寫這一課的機器連不到證交所，所以看到的是：

```text
the HTTP request to https://www.twse.com.tw/exchangeReport/STOCK_DAY_ALL failed: tunnel error: unsuccessful: error sending request: client error (Connect): tunnel error: unsuccessful
```

在你的電腦上，它可能真的下載到今天的股價，測試結果就看當天的資料。要寫 `let _http = ...`：開頭有底線但後面有名字，變數會留到測試結束。

### 數錯了請求

```text
assertion `left == right` failed: expected 1 request(s) to be sent, but 3 were: GET https://www.twse.com.tw/exchangeReport/STOCK_DAY_ALL?response=open_data, GET https://www.twse.com.tw/exchangeReport/STOCK_DAY_ALL?response=open_data, GET https://www.twse.com.tw/exchangeReport/STOCK_DAY_ALL?response=open_data
  left: 3
 right: 1
```

回 500 時有 `retry(3, ...)`，所以是 3 個。

### stdout 和 stderr 搞混

```text
expected stdout to contain "股價檔裡沒有股票"
exit code: 1
stdout:
stderr:
股價檔裡沒有股票
```

訊息就在 stderr，換成 `assert_error_output_contains`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo test --test q1` | `cargo test --example q1` |
| 題 2 | `cargo test --test q2` | `cargo test --example q2` |

一開始題 1 的 `taipei()` 也是 `todo!()`，所以四個都失敗：

```text
test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
```

### 題 1：撥時鐘

`taipei()` 寫好，第一個測試就會過；另外三個照檔案開頭的說明寫。

```text
test orders_placed_before_nine_trade_the_same_day ... ok
test orders_placed_on_friday_or_the_weekend_trade_on_monday ... ok
test prices_are_expected_from_four_on_weekdays ... ok
test an_import_is_tried_once_an_hour_until_the_prices_are_new ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
```

想確定測試會抓到錯，可以把 `app.travel(1.hour())` 那行刪掉，會看到：

```text
assertion failed: prices::are_due().await?
```

### 題 2：假的證交所

```text
test a_failing_exchange_is_tried_three_times_and_nothing_is_saved ... ok
test a_maintenance_page_is_not_saved_as_prices ... ok
test prices_are_downloaded_and_waiting_orders_settled ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
```

檔案裡的「小島半導體」和「山海電子」是練習用的公司，數字是編的。

## 小結

- 程式用 `laravel::now()` 拿時間，測試才能用 `travel_to`、`travel` 撥時鐘；撥了以後時鐘就停住。
- `date(...).at(...)` 沒有時區，一定要 `.in_tz(...)`；時區錯了會編譯，但結果差 8 小時。
- `client::fake().with(網址, 回應).prevent_stray_requests()`：不上網、對不上就報錯。變數要留著，別寫 `let _ =`。
- `http.assert_sent_count(n)` 數請求；假的請求重試不會等。
- `app.command("…")` 跑指令；`console` 的訊息在 stderr。

## 延伸閱讀

- Laravel for Rust 文件：`docs/testing.md`（Time travel、Testing console commands）
- `docs/http-client.md`（Retries、Faking responses、Inspecting requests、Stray requests）
- `docs/time.md`（The current time）
