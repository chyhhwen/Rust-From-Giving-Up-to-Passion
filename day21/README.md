# Day 21｜自選股：多對多關聯

[← Day 20](../day20/README.md)｜[課程總覽](../README.md)｜[Day 22 →](../day22/README.md)

> 第三週：會員和下單　·　預計 1 小時

## 今天的目標

- 認識多對多：一個人可以收藏很多支股票，一支股票也可以被很多人收藏。
- 用中間表 `stock_user` 和 `#[belongs_to_many]` 做「加入自選」和「取消自選」。
- 股票列表可以「只看自選股」，成交量大的排前面。

## 生活小故事：常去的店

小明的手機地圖裡有一個「收藏」清單，裡面有巷口的麵店和公司樓下的咖啡店。小美也收藏了那家咖啡店。

地圖公司不會在每家店的資料裡寫「誰收藏了我」，也不會在每個人的資料裡塞一長串店名。它另外記一本小冊子，每一行只寫兩件事：「小明，咖啡店」「小美，咖啡店」「小明，麵店」。

小明手滑按了兩次收藏，冊子裡也只該有一行「小明，咖啡店」。取消收藏時，劃掉那一行就好，咖啡店本身還在。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 收藏清單 | `user.watched_stocks()` |
| 那本小冊子 | 中間表 `stock_user` |
| 一行「小明，咖啡店」 | `stock_user` 的一列：`user_id`、`stock_id` |
| 同一行不能寫兩次 | `table.unique(["user_id", "stock_id"])` |
| 劃掉一行 | `detach(&stock)` |

## 原理

### 1. 中間表

`src/` 多了一個 migration：

```rust
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stock_user", |table| {
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("stock_id").constrained().cascade_on_delete();

            table.unique(["user_id", "stock_id"]);
        })
        .await
}
```

表名是兩個模型的名字照字母排、用底線接起來：`stock` 在 `user` 前面，所以是 `stock_user`。照這個規則取名，關聯就不用另外指定表名。

`cascade_on_delete()`：會員或股票被刪掉時，這張表裡相關的列也一起刪掉。

記得先跑一次 migrate：

```bash
cargo run --bin q1 -- migrate
```

### 2. `#[belongs_to_many]`

`src/models/user.rs` 多了一個關聯：

```rust
    /// 自選股。中間的 stock_user 表一列就是「誰加了哪支股票」。
    #[belongs_to_many]
    pub watched_stocks: BelongsToMany<Stock>,
```

它跟第 18 天的 `#[has_many]` 一樣，`user.watched_stocks()` 會產生一個查詢，只是這次要經過中間表。常用的有：

| 寫法 | 做的事 |
| --- | --- |
| `user.watched_stocks().query().filter(…).exists()` | 某支股票在不在自選裡 |
| `user.watched_stocks().query().pluck(Stock::id)` | 自選股的 id 全部撈出來 |
| `user.watched_stocks().attach(&stock)` | 加一列到 `stock_user` |
| `user.watched_stocks().detach(&stock)` | 從 `stock_user` 刪掉那一列 |

`detach` 只刪中間表的那一列，`stocks` 表裡的股票不會動。

### 3. 按兩次也不能出錯

看起來 `attach` 就是「加入自選」，但 `stock_user` 有唯一索引，同一個人同一支股票只能有一列。按鈕按第二次時 `attach` 會撞到它，畫面變成錯誤頁（實際的訊息在「常見錯誤」）。

網路慢的時候，使用者連按兩次是很常見的事。所以加入自選改用 `insert_or_ignore`，已經有這一列就不理它：

```rust
pub async fn store(user: Authenticated<User>, stock: Stock) -> laravel::Result<Redirect> {
    db::table("stock_user")
        .insert_or_ignore(values! { user_id: user.id, stock_id: stock.id })
        .await?;

    Ok(Redirect::back())
}
```

文件提醒過：`insert_or_ignore` 在 MySQL 可能連「不是重複」的錯誤也一起吞掉。這裡兩個欄位都是從登入的會員和網址的股票來的，不是使用者亂填的值，所以可以放心用。

路由跟第 20 天一樣，用同一個網址的 POST 和 DELETE 分開「加入」和「取消」：

```rust
route.post("/stocks/{stock}/watch", watch::store);
route.delete("/stocks/{stock}/watch", watch::destroy);
```

### 4. 只看自選股

股票列表的搜尋條件多一個 `watched`：

```rust
#[laravel::query]
#[derive(Serialize)]
pub struct StockFilters {
    #[default]
    #[validate(max_length(50))]
    q: String,
    #[default]
    watched: bool,
}
```

勾了「只看自選股」，網址會變成 `/stocks?q=&watched=1`。沒勾時網址裡沒有 `watched`，`#[default]` 讓它變成 `false`。

查詢時先把自選股的 id 撈出來，畫面上的 ★ 和篩選都用它：

```rust
let watched = user.watched_stocks().query().pluck(Stock::id).await?;

let mut stocks = Stock::query()
    .filter(Stock::code.starts_with(&filters.q) | Stock::name.contains(&filters.q))
    .filter(filters.watched.then(|| Stock::id.is_in(&watched)));
```

`filters.watched.then(|| …)` 是 Rust 的 `bool::then`：`true` 時得到 `Some(條件)`，`false` 時得到 `None`。`.filter(None)` 不會加任何條件。

一支自選都沒有的人勾了「只看自選股」，`is_in` 拿到空的清單，文件寫明「An empty `is_in` list matches no rows」，所以畫面是「找不到股票」，不會變成 SQL 錯誤。

### 5. 成交量大的排前面

股價在另一張表 `daily_prices`，要排序就得 join 進來。只 join 最近一天：

```rust
if let Some(latest_date) = prices::latest_date().await? {
    stocks = stocks
        .left_join(
            "daily_prices",
            DailyPrice::stock_id.eq(Stock::id) & DailyPrice::date.eq(latest_date),
        )
        .order_by(DailyPrice::volume.desc());
}
```

- 用 `left_join` 不用 `join`：那天沒有股價的股票也要留在列表裡，只是排在後面。
- 還沒匯入任何股價時 `latest_date()` 是 `None`，就不 join。
- 最後還是 `.order_by(Stock::code)`，成交量一樣時照代號排。

## 對照 trade-system

加入和取消自選跟題 1 一樣（`src/http/handlers/stocks/watch.rs`），註解寫的就是按兩次的問題：

```rust
pub async fn store(user: Authenticated<User>, stock: Stock) -> laravel::Result<Redirect> {
    // `attach` fails on a stock that's already watched, as when the button is pressed twice.
    db::table("stock_user")
        .insert_or_ignore(values! { user_id: user.id, stock_id: stock.id })
        .await?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, stock: Stock) -> laravel::Result<Redirect> {
    user.watched_stocks().detach(&stock).await?;

    Ok(Redirect::back())
}
```

股票列表多了一個「市場」的條件，因為它還有美股。只看台股的話，跟題 2 一樣：

```rust
    let watched = user.watched_stocks().query().pluck(Stock::id).await?;

    let mut stocks = Stock::query()
        .filter(Stock::market.eq(filters.market))
        .filter(Stock::code.starts_with(&filters.q) | Stock::name.contains(&filters.q))
        .filter(filters.watched.then(|| Stock::id.is_in(&watched)));

    // The most traded on the latest day come first.
    if let Some(latest_date) = prices::latest_date(filters.market).await? {
```

中間表的 migration 一字不差，在 `database/migrations/2026_12_02_140500_create_stock_user_table.rs`。

## 常見錯誤

### 用 `attach` 加入自選，按第二次就出錯

我把題 1 的 `store` 改成 `user.watched_stocks().attach(&stock).await?` 試了一次。第一次按「加入自選」正常，按鈕變成「取消自選」；用另一個分頁再送一次加入，就變成錯誤頁：

```text
Duplicate entry '1-1' for key 'stock_user.stock_user_user_id_stock_id_unique'
```

`1-1` 是 `user_id` 1、`stock_id` 1。唯一索引擋下了第二列，這是好事，資料沒有重複；只是使用者不該看到錯誤頁。

### `watched` 少了 `#[default]`

編譯會過。打開 `/stocks`（網址裡沒有 `watched`）直接得到 400 Bad Request。勾選框沒勾的時候，瀏覽器根本不會送這個欄位，所以布林值的篩選一定要有預設值。

### 換掉 `stocks::index` 以後，直接從 /login 登入出錯

題 2 在 `src/bin/q2.rs` 寫了自己的 `stocks::index`。直接打開 /login 登入，畫面是 500，終端機印出：

```text
`app::http::handlers::stocks::index` doesn't handle any route
```

`src/http/handlers/sessions.rs` 登入成功後寫的是：

```rust
    Ok(Redirect::intended(stocks::index, ()))
```

`Redirect::intended` 和 `redirect!` 記的是**哪一個函式**，不是網址。題 2 把 `/stocks` 交給 `src/bin/q2.rs` 裡的函式，`src/` 裡那一個已經沒有路由，就找不到網址了。（註冊後的 `redirect!(stocks::index)` 也一樣。）

先打開 <http://127.0.0.1:8000/stocks?watched=1>，被帶去登入，登入完會回到原本那一頁，這時用的是記下來的網址，就不會出錯。第 25 天的 `src/` 讓登入改成回到「資產」頁，這個問題就不見了。

模板裡的 `route("stocks::index")` 沒有這個問題，它是用名字找的，兩個 `index` 都叫 `stocks::index`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1 -- migrate`，再 `cargo run --bin q1`，登入後打開 <http://127.0.0.1:8000/stocks/2301> | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2`，打開 <http://127.0.0.1:8000/stocks?watched=1> | `cargo run --example q2` |

### 題 1：加入自選、取消自選

參考解答（小明登入）：

| 做的事 | 結果 |
| --- | --- |
| 打開 2301 的頁面 | 標題下面多一個「加入自選」按鈕 |
| 按「加入自選」 | 回到同一頁，按鈕變成「取消自選」，`stock_user` 多一列 `1 1` |
| 再送一次加入（另一個分頁） | 一樣是「取消自選」，`stock_user` 還是只有一列 |
| 按「取消自選」 | 按鈕變回「加入自選」，`stock_user` 那一列不見了 |

```text
mysql> select * from stock_user;
+---------+----------+
| user_id | stock_id |
+---------+----------+
|       1 |        1 |
+---------+----------+
```

### 題 2：只看自選股

小明把 2301 和 6201 加進自選以後，參考解答打開 /stocks（成交股數是最近一天 2026-12-07 的，也就是 `data/practice-5.csv`）：

```text
代號       成交股數
2603       32,048,000
2301 ★     25,848,000
2881       12,948,000
0099       10,418,000
2302        8,668,000
1216        3,758,000
6201 ★      1,598,000
3008          414,000
```

勾「只看自選股」：

```text
代號       成交股數
2301 ★     25,848,000
6201 ★      1,598,000
```

再加上搜尋 `23`，只剩 `2301 ★`。

還沒加任何自選的小美勾「只看自選股」，看到的是「找不到股票」。

## 小結

- 多對多用中間表，表名是兩個模型名字照字母排：`stock_user`。
- `#[belongs_to_many]` 給你 `attach`、`detach` 和經過中間表的查詢。
- 唯一索引守住資料；`insert_or_ignore` 讓按兩次也不出錯。
- 布林篩選要 `#[default]`；`bool::then` 讓條件可有可無。
- `redirect!` 和 `Redirect::intended` 認的是函式，不是網址。

## 延伸閱讀

- Laravel for Rust 文件：`docs/model-relationships.md`（Belongs to many、Attaching and syncing join rows）、`docs/queries.md`（Joins、Inserts）、`docs/migrations.md`、`docs/urls.md`、`docs/responses.md`
