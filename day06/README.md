# Day 6｜日期、時區和民國年

[← Day 5](../day05/README.md)｜[課程總覽](../README.md)｜[Day 7 →](../day07/README.md)

> 第一週：純 Rust 的交易規則　·　預計 1 小時

## 今天的目標

- 認識 `laravel::time` 的三種型別：`Timestamp`、`ZonedDateTime`、`civil::Date`。
- 把證交所的民國年日期（`1151202`）讀成 `Date`，也能寫回去。
- 算出一筆委託要用哪一天的股價撮合，並且避開「時間少 8 小時」的陷阱。

## 生活小故事：跨國視訊

阿傑在倫敦唸書，跟台北的小明約視訊。阿傑傳訊息說「明天早上 9 點」，結果小明準時上線，等了一個小時都沒有人。原來阿傑說的是倫敦的 9 點，台北已經是下午 5 點了。

從那次以後，他們約時間都講清楚「台北時間」。小明還發現，每個人的手機裡存的其實是同一個「瞬間」，只是顯示的時候各自換成當地的時鐘。

交易系統也一樣。伺服器和資料庫一律用 UTC 存時間（就是倫敦冬天的時間），但「開盤」是台北的 9:00。要判斷一筆委託是不是在開盤前送出，一定要先換成台北時間再比。忘了換，就會像阿傑一樣差了 8 小時。

| 故事裡 | Rust 裡 |
| --- | --- |
| 同一個瞬間 | `Timestamp`（例如 `2026-12-14T01:00:00Z`） |
| 換成台北的時鐘 | `timestamp.in_tz("Asia/Taipei")` → `ZonedDateTime` |
| 月曆上的某一天 | `civil::Date` |
| 「台北早上 9 點」 | `const OPENS_AT: Time = time(9, 0, 0, 0)` |

## 原理

### 1. 三種時間

Laravel for Rust 把 [Jiff](https://docs.rs/jiff) 這個日期函式庫整個放在 `laravel::time` 底下，不用另外加依賴。這門課會用到三種型別：

| 型別 | 是什麼 | 例子 |
| --- | --- | --- |
| `Timestamp` | 一個瞬間，跟時區無關 | `2026-12-14T01:00:00Z`（`Z` 代表 UTC） |
| `ZonedDateTime` | 一個瞬間加上一個時區，可以問「那裡是幾月幾號幾點」 | `2026-12-14T09:00:00+08:00[Asia/Taipei]` |
| `civil::Date` | 月曆上的一天，沒有時間也沒有時區 | `2026-12-14` |

上面的 `Timestamp` 和 `ZonedDateTime` 是同一個瞬間。資料庫存 `Timestamp`；要問「台北現在是星期幾、幾點」時，才用 `in_tz` 換成 `ZonedDateTime`。

股價是「哪一天」的，跟幾點無關，所以用 `Date`。

### 2. 民國年

證交所的檔案寫 `1151202`，意思是民國 115 年 12 月 2 日。民國年加 1911 就是西元年，所以是 2026-12-02。用整數除法拆開：

```rust
let number: i32 = 1151202;
number / 10_000        // 115
number / 100 % 100     // 12
number % 100           // 2
```

`Date::new(year: i16, month: i8, day: i8)` 會檢查這一天存不存在，2 月 30 日會回傳 `Err`。型別是 `i16`、`i8`，所以 `i32` 要用 `i16::try_from` 轉，數字太大時一樣回傳 `Err`。

### 3. 在回傳 `Option` 的函式裡用 `?`

讀文字可能失敗的地方有好幾個：不是數字、年份放不進 `i16`、沒有這一天。每個都 `match` 會很長。函式回傳 `Option` 的話，`?` 可以接在 `Option` 後面，遇到 `None` 就直接回傳 `None`。`Result` 要先用 `.ok()` 變成 `Option`：

```rust
fn parse_minguo(text: &str) -> Option<Date> {
    let number: i32 = text.trim().parse().ok()?;
    let year = i16::try_from(number / 10_000 + 1911).ok()?;
    // ...
    Date::new(year, month, day).ok()
}
```

第 7 天以後我們會回傳 `laravel::Result`，到時候不用 `.ok()`，`?` 直接把錯誤往上傳。

### 4. 委託算哪一天

規則：在台北 9:00 開盤前送出，用今天的股價撮合；9:00（含）以後送出，用下一個交易日的。遇到週末就往後跳。

```rust
let now = now.in_tz(TIMEZONE)?;   // 先換成台北時間
let mut date = now.date();

if now.time() >= OPENS_AT {
    date = date.tomorrow()?;
}

while date.is_weekend() {
    date = date.tomorrow()?;
}
```

`is_weekend` 不是 Jiff 本身的方法，是 `laravel::time::Dates` 這個 trait 加上去的，要 `use laravel::time::Dates;` 才能用。

國定假日呢？系統不知道哪天放假，也不需要知道：假日沒有股價，委託會一直等，直到下一次匯入股價（第 22 天）。trade-system 也是這樣做的。

### 5. 時間少 8 小時

`laravel::now()` 回傳的是 UTC。台北週五早上 7:30，UTC 還是週四晚上 11:30。如果直接拿 UTC 的日期，委託會被算成週四，可是週四早就收盤了。所以規則只有一條：**比日期、比幾點之前，一定先 `in_tz("Asia/Taipei")`。** 題 2 的第三個例子就是這種情況。

## 對照 trade-system

民國年的日期在 `src/actions/prices.rs`，跟題 1 幾乎一樣，只是回傳 `laravel::Result`，錯誤訊息會說是哪一段文字讀不懂：

```rust
/// Reads a date with a Minguo year, such as `1151202` for 2026-12-02.
fn parse_date(text: &str) -> laravel::Result<Date> {
    let number: i32 = text.parse().with_context(|| format!("{text:?} isn't a date"))?;

    Ok(Date::new(
        i16::try_from(number / 10_000 + 1911)?,
        i8::try_from(number / 100 % 100)?,
        i8::try_from(number % 100)?,
    )?)
}
```

委託算哪一天在 `src/models/order.rs`：

```rust
    /// The date of `market`'s next session that still takes orders: one that hasn't opened, or with live quotes in
    /// Taiwan one that hasn't closed. Holidays aren't known here, so an order for one settles with the first prices
    /// that come after it.
    pub fn next_trade_date(market: Market) -> laravel::Result<Date> {
        let now = laravel::now().in_tz(market.timezone())?;
        let cutoff = if market == Market::Tw && quotes::enabled() {
            market.closes_at()
        } else {
            market.opens_at()
        };
        let mut date = now.date();

        if now.time() >= cutoff {
            date = date.tomorrow()?;
        }

        while date.is_weekend() {
            date = date.tomorrow()?;
        }

        Ok(date)
    }
```

trade-system 有美股（紐約時間 9:30 開盤），還有即時行情（開盤後到收盤前也能下單），所以時區和截止時間要看市場。迷你交易系統只有台股收盤撮合，時區固定是 `Asia/Taipei`、截止時間固定是 9:00。

另一個差別：trade-system 直接呼叫 `laravel::now()`，題 2 則是把 `now` 當參數傳進來，這樣同一個函式可以試很多個時間。第 28 天會學到測試裡怎麼「移動時鐘」，到時候就能直接用 `laravel::now()` 了。

## 常見錯誤

### 忘了 `use laravel::time::Dates`

```text
error[E0599]: no method named `is_weekend` found for struct `laravel::time::civil::Date` in the current scope
  --> src/main.rs:5:25
   |
 5 |     println!("{}", date.is_weekend());
   |                         ^^^^^^^^^^
   |
  ::: ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/laravel-rust-core-0.1.4/src/time/dates.rs:61:8
   |
61 |     fn is_weekend(&self) -> bool;
   |        ---------- the method is available for `laravel::time::civil::Date` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `Dates` which provides `is_weekend` is implemented but not in scope; perhaps you want to import it
   |
 1 + use laravel::prelude::Dates;
   |
```

trait 的方法要先 `use` 那個 trait 才看得到。`laravel::prelude::Dates` 和 `laravel::time::Dates` 是同一個，用哪個都可以。

### `i32` 直接丟給 `Date::new`

```rust
Date::new(number / 10_000 + 1911, number / 100 % 100, number % 100).ok()
```

```text
error[E0308]: arguments to this function are incorrect
   --> src/main.rs:5:5
    |
  5 |     Date::new(number / 10_000 + 1911, number / 100 % 100, number % 100).ok()
    |     ^^^^^^^^^ ----------------------  ------------------  ------------ expected `i8`, found `i32`
    |               |                       |
    |               |                       expected `i8`, found `i32`
    |               expected `i16`, found `i32`
```

編譯器建議 `.try_into().unwrap()`，但這會在讀到奇怪的資料時當掉。用 `i16::try_from(...).ok()?`，讀不懂就回傳 `None`。

### 用 UTC 的日期

```rust
let date = now.to_zoned(TimeZone::UTC).date(); // 或忘了 in_tz
```

這會編譯，也會跑，但台北 0:00～8:00 送出的委託都會被算到前一天。這種錯誤不會有編譯器幫你抓，只能靠題 2 這種「剛好在邊界」的例子，和第 28 天的測試。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |

### 題 1：民國年的日期

寫 `parse_minguo` 和 `to_minguo`。

參考解答的輸出：

```text
    1151202 → 2026-12-02（Wednesday），寫回去是 1151202
   1151207  → 2026-12-07（Monday），寫回去是 1151207
    1000101 → 2011-01-01（Saturday），寫回去是 1000101
    1150230 → 讀不懂
  115/12/02 → 讀不懂
            → 讀不懂
```

`1150230` 是 2 月 30 日，`Date::new` 回傳 `Err`，所以讀不懂。

### 題 2：委託算哪一天

寫 `next_trade_date` 和 `opening`。

參考解答的輸出：

```text
UTC 2026-12-14T00:30:00Z = 台北 12-14 08:30 Monday → 交易日 2026-12-14，開盤是 UTC 2026-12-14T01:00:00Z
UTC 2026-12-14T01:00:00Z = 台北 12-14 09:00 Monday → 交易日 2026-12-15，開盤是 UTC 2026-12-15T01:00:00Z
UTC 2026-12-10T23:30:00Z = 台北 12-11 07:30 Friday → 交易日 2026-12-11，開盤是 UTC 2026-12-11T01:00:00Z
UTC 2026-12-11T06:00:00Z = 台北 12-11 14:00 Friday → 交易日 2026-12-14，開盤是 UTC 2026-12-14T01:00:00Z
UTC 2026-12-12T02:00:00Z = 台北 12-12 10:00 Saturday → 交易日 2026-12-14，開盤是 UTC 2026-12-14T01:00:00Z
```

第三行就是「UTC 還是週四，台北已經週五」的例子。最後兩行是週五下午和週六送出的委託，都等到下週一。

## 小結

- `Timestamp` 是瞬間，`ZonedDateTime` 是瞬間加時區，`Date` 是月曆上的一天。資料庫存 UTC，比較前先換成台北時間。
- 民國年加 1911；`Date::new` 會檢查日期存不存在。
- 在回傳 `Option` 的函式裡，`.ok()?` 讓每個可能失敗的步驟只要一行。
- 9:00 前算今天、之後算下一個交易日，跳過週末；假日靠「沒有股價就等」解決。

## 延伸閱讀

- 《Rust 程式設計語言》[9.2 可復原的錯誤與 Result](https://rust-lang.tw/book-tw/ch09-02-recoverable-errors-with-result.html)：`?` 運算子
- 《Rust 程式設計語言》[10.2 Trait：定義共同行為](https://rust-lang.tw/book-tw/ch10-02-traits.html)
- [Jiff 文件](https://docs.rs/jiff)
