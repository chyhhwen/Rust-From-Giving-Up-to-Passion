# Day 14｜匯入股價檔：upsert 和預先載入

[← Day 13](../day13/README.md)｜[課程總覽](../README.md)｜[Day 15 →](../day15/README.md)

> 第二週：把規則搬進 Laravel　·　預計 1 小時

## 今天的目標

- 把第 7 天讀過的股價檔存進資料庫：一次存很多列，用 `upsert` 做到「有就更新、沒有就新增」。
- 用 `.with(...)` 預先載入關聯，知道為什麼不能「一筆一筆去查」。
- 第二週結束時，迷你交易系統已經有規則、網站、資料表和真正的股價。

## 生活小故事：月底對帳

小明在家裡的小雜貨店幫忙。每天晚上，批發商傳來一張價目表，上面有幾百樣商品。小明要把價目表抄進店裡的帳本：帳本裡已經有的商品就改價錢，沒有的就新增一行。

一開始他一樣一樣做：先翻帳本找這樣商品，找到就改、找不到就新增。幾百樣要翻幾百次。後來他學聰明了：把整張價目表交給店裡的系統，跟它說「用商品編號對，有的改價錢、沒有的新增」，一次就好。

月底對帳時也一樣。要列出「漲價最多的商品和它的廠商」，如果每列一樣商品就打一次電話問廠商名字，要打幾百通。不如一開始就把「商品和廠商」一起印出來。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 批發商的價目表 | `data/practice-1.csv` |
| 用商品編號對 | `upsert` 的第二個參數 `[Stock::code]` |
| 有的改價錢 | `upsert` 的第三個參數 `(Stock::name, Stock::kind)` |
| 整張交給系統，一次就好 | `Stock::upsert(rows, ...)` 一個 SQL |
| 每樣商品打一次電話 | N+1 查詢 |
| 一開始就一起印出來 | `.with(DailyPrice::stock)` |

## 原理

### 1. 匯入的流程

```text
股價檔 ──讀 CSV──▶ Vec<Quote> ──挑我們交易的──▶ Vec<(Quote, StockKind)>
                                          │
                     Stock::upsert ◀──────┤  先存股票，才有 id
                                          │
            代號 → id 的 HashMap ◀─ Stock::all()
                                          │
                DailyPrice::upsert ◀──────┘  再存股價，用 id 連到股票
```

讀檔的部分第 7 天做過了，今天 `src/actions/prices.rs` 裡已經有 `Quote`（CSV 的一列）和 `parse_date`（第 6 天的民國年）。

### 2. `row!` 和 `upsert`

```rust
let stocks = quotes.iter().map(|(quote, kind)| {
    row!(Stock {
        code: &quote.code,
        name: &quote.name,
        kind: *kind
    })
});

Stock::upsert(stocks, [Stock::code], (Stock::name, Stock::kind)).await?;
```

- `row!` 長得跟 `create!` 一樣，但它只做出「一列」，還沒有存。少了一定要給的欄位一樣會編譯失敗。
- `upsert` 的三個參數：要存的列、用哪些欄位判斷「是不是同一列」、同一列的話要更新哪些欄位。
- 用來判斷的欄位一定要有唯一鍵：`stocks.code` 有 `.unique()`，`daily_prices` 有 `(stock_id, date)` 的唯一鍵（第 13 天你撞過它）。
- 不管幾列，都是一個 SQL 送出去。同一個檔案匯入兩次也不會重複。

股價要用 `stock_id` 連到股票，所以先存股票，再用 `Stock::all()` 做出「代號 → id」的對照表。

### 3. 沒有成交的股票

第 3 天的檔案裡，1216 好食食品一整天沒有人買賣，證交所把它的價格欄位留空。股票照樣存（名字可能改了），股價跳過：

```rust
for (quote, _) in quotes.iter().filter(|(quote, _)| !quote.close.is_empty()) {
```

所以第 3 天會印出「8 支股票、7 筆股價」。

### 4. `.with`：預先載入關聯

題 2 要印出每一筆股價的股票代號和名字。股價在 `daily_prices`，名字在 `stocks`。如果每一筆股價再去查一次股票，100 筆股價就是 1 + 100 次查詢，這叫「N+1 查詢」，資料一多網站就變慢。

```rust
let prices = DailyPrice::query()
    .filter(DailyPrice::date.eq(date))
    .with(DailyPrice::stock)
    .get()
    .await?;
```

`.with(DailyPrice::stock)` 讓 Laravel 先查股價，再用一次查詢把這些股價的股票全部抓回來，總共兩次。之後 `price.stock.name` 就能直接用。

Laravel for Rust 不會偷偷幫你一筆一筆查：忘了 `.with` 就直接 panic（見常見錯誤），所以 N+1 在這裡不會悄悄發生。

## 對照 trade-system

trade-system 的 `src/actions/prices.rs` 跟題 1 幾乎一模一樣，差在它直接從證交所下載（第 26 天會教），而且只拿台股的 id：

```rust
    Stock::upsert(stocks, [Stock::code], (Stock::name, Stock::kind)).await?;

    let ids: HashMap<String, i64> = Stock::query()
        .filter(Stock::market.eq(Market::Tw))
        .get()
        .await?
        .into_iter()
        .map(|stock| (stock.code, stock.id))
        .collect();
```

存股價那一段有一行註解說明為什麼漲跌讀不懂就當 0：

```rust
            // The change is only shown, or used to tell a locked stock, so an odd one shouldn't stop everyone's orders.
            change: quote.change.parse::<Decimal>().unwrap_or_default(),
```

指令本身（`src/console/import_prices.rs`）很短，事情都交給 `actions`：

```rust
#[command("prices:import")]
async fn import_prices(console: &mut Console) -> laravel::Result<()> {
    let date = prices::import().await?;
    let settled = orders::follow_session(date).await? + orders::settle(Market::Tw, date).await?;

    console.success(format!("已匯入 {date} 的股價，結算了 {settled} 筆委託"));

    Ok(())
}
```

匯入完馬上結算委託，第 22 天會接上這一段。

## 常見錯誤

### 忘了 `.with`

```text
panic at src/main.rs:39:41: DailyPrice::stock isn't loaded; add `.with(DailyPrice::stock)` to the query
```

訊息直接告訴你要加什麼。

### `row!` 少了欄位

```text
error[E0080]: evaluation panicked: can't insert a `Stock` without `name`
    --> src/main.rs:4:26
     |
   4 |     let rows = vec![row!(Stock { code: "2301", kind: StockKind::Common })];
     |                          ^^^^^ evaluation of `f::{closure#0}::_` failed inside this call
```

跟昨天的 `create!` 一樣，在編譯時就擋下來。

### 檔案格式不對

```text
股價檔的格式不對: CSV deserialize error: record 1 (line: 2, byte: 21): missing field `日期`
```

`Quote` 用 `#[serde(rename = "日期")]` 對應欄位名稱，檔案的第一行不是證交所的格式就會這樣。前面那句「股價檔的格式不對」是 `.context(...)` 加上去的。

### 找不到檔案

```text
讀不到 ../data/nope.csv: No such file or directory (os error 2)
```

`cargo run` 是在 `day14/` 裡執行的，所以練習資料在 `../data/`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1 -- prices:import ../data/practice-1.csv` | `cargo run --example q1 -- prices:import ../data/practice-1.csv` |
| 題 2 | `cargo run --bin q2 -- prices:movers 2026-12-02` | `cargo run --example q2 -- prices:movers 2026-12-02` |

### 題 1：匯入股價檔

讀檔已經寫好了，把股票和股價存進資料庫。參考解答：

```text
$ cargo run --example q1 -- prices:import ../data/practice-1.csv
已匯入 2026-12-01 的股價：8 支股票、8 筆股價
$ cargo run --example q1 -- prices:import ../data/practice-2.csv
已匯入 2026-12-02 的股價：8 支股票、8 筆股價
$ cargo run --example q1 -- prices:import ../data/practice-3.csv
已匯入 2026-12-03 的股價：8 支股票、7 筆股價
```

檔案裡有 10 支，00999B 和 9105 不是我們交易的，所以是 8 支。再匯入一次 `practice-1.csv` 也一樣是「8 支股票、8 筆股價」，不會重複。

昨天用 `stocks:add` 新增的 2302 會被股價檔的名字蓋過去，這正是 `upsert` 第三個參數的意思。

### 題 2：一天的漲跌排行

匯入前三天以後，參考解答：

```text
$ cargo run --example q2 -- prices:movers 2026-12-02
2026-12-02 漲最多：
  2603 藍鯨航運 收 54.60（9.86%）
  2302 山海電子 收 152.50（1.33%）
  2301 小島半導體 收 1000.00（1.11%）
2026-12-02 跌最多：
  6201 小確幸生技 收 7.95（-9.97%）
鎖漲停：2603 藍鯨航運
鎖跌停：6201 小確幸生技
$ cargo run --example q2 -- prices:movers 2026-12-03
2026-12-03 漲最多：
  2603 藍鯨航運 收 56.70（3.85%）
  2302 山海電子 收 156.00（2.30%）
  3008 遠望光學 收 2210.00（1.38%）
2026-12-03 跌最多：
  6201 小確幸生技 收 7.79（-2.01%）
  2301 小島半導體 收 985.00（-1.50%）
  0099 練習台灣五十 收 62.80（-0.55%）
$ cargo run --example q2 -- prices:movers 2026-12-09
2026-12-09 沒有股價，先用 prices:import 匯入
```

鎖漲停的 2603 只漲了 9.86%，不是 10%：漲停價是前一天收盤價的 1.1 倍，再往下對齊到升降單位。49.70 × 1.1 = 54.67，這個價位一格是 0.10，所以漲停價是 54.60。第 29 天會把這個規則寫進下單的檢查。

## 小結

- `row!` 做出一列，`upsert` 一次存很多列：用唯一的欄位判斷是不是同一列，同一列就更新指定的欄位。
- 有關聯的表要照順序存：先存股票拿到 id，再存股價。
- 要用到關聯就 `.with(...)` 預先載入，避免 N+1；忘了的話 Laravel for Rust 會直接告訴你。
- 第二週結束：迷你交易系統有了交易規則、網站骨架、資料表和五天的練習股價。

## 延伸閱讀

- Laravel for Rust 文件：`docs/models.md`（upsert）、`docs/model-relationships.md`（eager loading）、`docs/queries.md`
- 第 7 天：讀 CSV 和為什麼價格要先當文字讀
