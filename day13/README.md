# Day 13｜Model：用 struct 操作資料表

[← Day 12](../day12/README.md)｜[課程總覽](../README.md)｜[Day 14 →](../day14/README.md)

> 第二週：把規則搬進 Laravel　·　預計 1 小時

## 今天的目標

- 用 `#[model]` 把資料表變成 Rust 的 struct，查詢不用再自己寫欄位名字。
- 用 `create!` 新增、`update!` 修改。
- 用關聯（relationship）從一支股票找到它的股價。

## 生活小故事：會員卡

小美在咖啡店打工。以前她用一本登記簿記會員：翻到某一頁、找到某一格、用鉛筆改點數，常常改錯格。後來店裡換成會員卡系統：刷卡就跳出這個人的資料，要改點數就按「+1」，系統自己記下修改時間。每張卡還連著「消費紀錄」，按一下就列出這個人最近買了什麼。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 登記簿，自己找格子 | 第 12 天的 `db::table("stocks")` |
| 會員卡系統 | `#[model] struct Stock` |
| 刷卡找人 | `Stock::query().filter(...).first()` |
| 辦新卡 | `create!(Stock { ... })` |
| 按「+1」 | `update!(stock { ... })` |
| 系統自己記修改時間 | `created_at`、`updated_at` 自動填 |
| 連著消費紀錄 | `#[has_many] prices`、`stock.prices()` |

## 原理

### 1. `#[model]`：一個 struct 對應一張資料表

今天的 `src/models/stock.rs` 多了這段：

```rust
#[model(route_key = "code")]
pub struct Stock {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub kind: StockKind,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub prices: HasMany<DailyPrice>,
    #[has_one(latest_of_many = DailyPrice::date)]
    pub latest_price: HasOne<Option<DailyPrice>>,
}
```

- struct 叫 `Stock`，資料表就是 `stocks`：名字轉成小寫、加上複數。`DailyPrice` 對應 `daily_prices`。
- 每個欄位對應資料表的一欄，型別要對得上：`kind` 是字串欄位，存的是 `common` 或 `etf`，讀出來變成 `StockKind`。
- `route_key = "code"` 是給網址用的，第 15 天的 `/stocks/2301` 會用代號找股票，而不是用 `id`。

`src/models/daily_price.rs` 也一樣，多了一個 `#[belongs_to] pub stock: BelongsTo<Stock>`：每一天的股價屬於一支股票，靠的是 `stock_id` 這一欄。

### 2. 查詢

```rust
let stock = Stock::query().filter(Stock::code.eq(&code)).first().await?;
```

- `Stock::code` 是 `#[model]` 幫每個欄位產生的「欄位名字」。打錯字會編譯失敗，不會到執行時才發現。
- `.first()` 回傳 `Option<Stock>`：找不到是 `None`。要很多筆用 `.get()`，回傳 `Vec<Stock>`。
- 比較用 `.eq`、`.lt`（小於）、`.gt`（大於）；排序用 `.order_by(Stock::code.asc())` 或 `.desc()`；`.limit(5)` 只拿五筆。

### 3. `create!` 和 `update!`

```rust
use laravel::model::{create, update};

let stock = create!(Stock { code: code, name: name, kind: kind }).await?;
```

`create!` 只要寫「一定要你給的欄位」：`id` 由資料庫產生，`created_at`、`updated_at` 自動填現在的時間，關聯不是欄位。少寫了一定要給的欄位，**編譯時**就會被擋下來（見常見錯誤）。

```rust
update!(stock { name: name }).await?;
```

`update!` 改資料庫，也同時改你手上的 `stock`，所以 `stock` 要是 `mut`。`updated_at` 也會自動更新。數字欄位可以寫 `update!(holding { quantity += 1000 })`，第 22 天交割時會用到。

### 4. 關聯

`#[has_many] pub prices: HasMany<DailyPrice>` 讓你從一支股票找它所有的股價：

```rust
let prices = stock.prices().order_by(DailyPrice::date.desc()).limit(5).get().await?;
```

`stock.prices()` 其實就是「`daily_prices` 裡 `stock_id` 等於這支股票的 `id`」，後面可以接任何查詢的方法。

`#[has_one(latest_of_many = DailyPrice::date)]` 是「日期最大的那一天」，也就是最新的收盤價。第 15 天列出很多股票時，會用 `.with(Stock::latest_price)` 一次把它們的最新價格都抓出來。

反過來，新增股價時用 `stock: &stock` 告訴 `create!` 這一天屬於哪支股票，它會幫你填 `stock_id`：

```rust
create!(DailyPrice { stock: &stock, date: date, /* ... */ }).await?;
```

## 對照 trade-system

trade-system 的 `src/models/stock.rs` 裡，`Stock` 幾乎和我們的一樣，只多了 `market`（台股或美股）：

```rust
#[model(route_key = "code")]
pub struct Stock {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub kind: StockKind,
    #[default]
    pub market: Market,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub prices: HasMany<DailyPrice>,
    #[has_one(latest_of_many = DailyPrice::date)]
    pub latest_price: HasOne<Option<DailyPrice>>,
}
```

`#[default]` 表示 `create!` 沒寫 `market` 的話，就用 `Market` 的預設值（台股）。我們的課程只做台股，所以沒有這一欄。

股票頁（`src/http/handlers/stocks.rs`）拿最近一年的股價，跟題 2 的寫法一樣：

```rust
    // About a year of sessions, for the chart.
    let prices = stock
        .prices()
        .order_by(DailyPrice::date.desc())
        .limit(250)
        .get()
        .await?;
```

交割時（`src/actions/orders.rs`）用 `update!` 加減持股：

```rust
            update!(holding { quantity += order.quantity, cost += charges.cost() }).await?;
```

## 常見錯誤

### `update!` 的變數不是 `mut`

```text
error[E0596]: cannot borrow `stock` as mutable, as it is not declared as mutable
 --> src/main.rs:5:17
  |
5 |         update!(stock { name: "新名字" }).await?;
  |                 ^^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
4 |     if let Some(mut stock) = Stock::query().filter(Stock::code.eq(code)).first().await? {
  |                 +++
```

照著 `help` 加上 `mut`。

### `create!` 少了欄位

```text
error[E0080]: evaluation panicked: can't create a `Stock` without `kind`
    --> src/main.rs:4:13
     |
   4 |     create!(Stock { code: "2302", name: "山海電子" }).await?;
     |             ^^^^^ evaluation of `add::{closure#0}::_` failed inside this call
```

錯誤訊息很長，看第一行就好：少了 `kind`。這是編譯時的檢查，不會讓你存進一筆缺資料的股票。

### `Decimal` 被搬走

```text
error[E0507]: cannot move out of `previous.close` which is behind a shared reference
 --> src/main.rs:4:13
  |
4 |     close - previous.close
  |             ^^^^^^^^^^^^^^ move occurs because `previous.close` has type `laravel::numeric::Decimal`, which does not implement the `Copy` trait
```

第 5 天看過了。`Decimal` 不是 `Copy`，用參考相減：`&close - &previous.close`。

### 忘了 `use laravel::model::create`

```text
error: cannot find macro `create` in this scope
 --> src/main.rs:3:5
  |
3 |     create!(Stock { code: "2302", name: "山海電子", kind: app::models::StockKind::Common }).await?;
  |     ^^^^^^
```

`create!`、`update!` 要自己 `use`，它們不在 `laravel::prelude` 裡。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1 -- stocks:add 2302 山海電子` | `cargo run --example q1 -- stocks:add 2302 山海電子` |
| 題 2 | `cargo run --bin q2 -- stocks:show 2302` | `cargo run --example q2 -- stocks:show 2302` |

用的是第 12 天建好的資料庫。還沒做過的話，先 `cargo run --bin q1 -- migrate`。

### 題 1：用模型新增或改名

把第 12 天的 `stocks:add` 改成用 `Stock`：沒有這支就新增，有的話就改名字。參考解答（`id` 和時間會跟你的不一樣）：

```text
$ cargo run --example q1 -- stocks:add 2302 山海電子
已新增 2302 山海電子（id 4，2026-12-14T07:27:03.099362Z）
$ cargo run --example q1 -- stocks:add 2302 山海電子工業
2302 改名：山海電子 → 山海電子工業（id 4）
```

時間是 UTC，所以台灣下午三點多印出來是 `07:27`。

### 題 2：股價和關聯

寫兩個指令：`prices:add` 記下一天的收盤價，漲跌用前一天的收盤價算；`stocks:show` 列出最近五天。參考解答：

```text
$ cargo run --example q2 -- prices:add 2302 2026-12-01 150.5
2302 2026-12-01 收 150.50（0）
$ cargo run --example q2 -- prices:add 2302 2026-12-02 152.5
2302 2026-12-02 收 152.50（2.00）
$ cargo run --example q2 -- prices:add 2302 2026-12-03 156
2302 2026-12-03 收 156.00（3.50）
$ cargo run --example q2 -- stocks:show 2302
2302 山海電子（普通股）
  2026-12-03 收 156.00（3.50）
  2026-12-02 收 152.50（2.00）
  2026-12-01 收 150.50（0）
$ cargo run --example q2 -- stocks:show 2603
找不到代號 2603，先用 stocks:add 新增
```

`create!` 回傳的是存進資料庫之後的樣子：`daily_prices` 的價格欄位存到小數第二位，所以你輸入 `156`，印出來是 `156.00`。

同一天再記一次會被 `daily_prices` 的唯一鍵擋下來：

```text
$ cargo run --example q2 -- prices:add 2302 2026-12-03 157
Duplicate entry '4-2026-12-03' for key 'daily_prices.daily_prices_stock_id_date_unique' (Connection: mysql, Driver: MySQL, SQL: insert into `daily_prices` (`stock_id`, `date`, `open`, `high`, `low`, `close`, `change`, `volume`) values (?, ?, ?, ?, ?, ?, ?, ?))
```

日期打錯的話，指令列會先擋下來：

```text
$ cargo run --example q2 -- prices:add 2302 2026-13-01 1
invalid value `2026-13-01` for `<DATE>`
expected a number from the required range of 1 to 12
```

## 小結

- `#[model]` 讓一個 struct 對應一張資料表，欄位名字變成 `Stock::code` 這種編譯器看得懂的東西。
- `create!` 只寫一定要給的欄位，少了會編譯失敗；`update!` 同時改資料庫和手上的變數。
- `#[has_many]`、`#[has_one]`、`#[belongs_to]` 把資料表串起來，`stock.prices()` 後面可以接任何查詢。

## 延伸閱讀

- Laravel for Rust 文件：`docs/models.md`、`docs/model-relationships.md`、`docs/queries.md`
- Rust 官方中文書：[第 5 章 結構體](https://rust-lang.tw/book-tw/ch05-00-structs.html)
