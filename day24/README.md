# Day 24｜資產頁：現金、持股、損益

[← Day 23](../day23/README.md)｜[課程總覽](../README.md)｜[Day 25 →](../day25/README.md)

> 第四週：結算、排程和測試　·　預計 1 小時

## 今天的目標

- 做一個「資產」頁：現金、委託保留、股票市值、損益，和持股明細。
- 一次載入兩層關聯：持股 → 股票 → 股票的最新股價。
- 用 `#[laravel::auth::page(home)]` 指定「登入後的首頁」。

## 生活小故事：月底對帳

月底小美打開記帳本，想知道一開始的 100 萬現在變成多少：

- 錢包裡的現金：240,406。
- 託阿傑代買、先預付給他的錢：89,126。還沒買到，這筆錢還是小美的。
- 手上的東西：腳踏車、相機……不看當初花多少，看**現在**拿去賣值多少。今天的行情一共 674,800。
- 三個加起來減掉一開始的 100 萬，就是賺或賠：+4,332。

手上的東西如果最近沒有人在買賣、查不到行情，就先用當初買的價錢算。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 錢包裡的現金 | `user.cash` |
| 預付給阿傑的錢 | 等待中委託的 `reserved` 加總 |
| 東西現在值多少 | 持股的 `value()`：最新收盤價 × 股數 |
| 查不到行情就用買價 | `.unwrap_or(holding.cost)` |
| 一開始的 100 萬 | `market::STARTING_CASH` |

## 原理

### 1. 今天 `src/` 的變動

第 23 天的題 2 搬進了 `src/`：

- `actions::orders::settle` 撮合買進和賣出，沒成交的失效。第 20 天的取消也改用同一個 `close`。
- `prices:import` 匯入以後直接撮合，印出「已匯入 2026-12-17 的股價，結算了 2 筆委託」。`orders:settle` 指令拿掉了。
- 多了 `resources/views/dashboard.html`，今天的練習用它。

### 2. 市值：最新收盤價 × 股數

```rust
fn value(holding: &Holding) -> i64 {
    holding
        .stock
        .latest_price
        .as_ref()
        .map(|price| market::value(&price.close, holding.quantity))
        .unwrap_or(holding.cost)
}
```

- `latest_price` 是第 13 天的 `#[has_one(latest_of_many = DailyPrice::date)]`，型別是 `Option<DailyPrice>`。
- `.as_ref()` 把 `&Option<DailyPrice>` 變成 `Option<&DailyPrice>`，才不會想把股價從 `holding` 裡搬走。
- `market::value` 是第 3 天的 `value`：價格 × 股數，小數捨去。
- 沒有股價（`None`）就用成本，至少不會把持股算成 0 元。

### 3. 兩層的 eager loading

`value` 要讀 `holding.stock.latest_price`，所以查持股時要載入股票，**也要載入股票的最新股價**：

```rust
let holdings = user
    .holdings()
    .with(Holding::stock.with(Stock::latest_price))
    .order_by(Holding::id)
    .get()
    .await?;
```

`Holding::stock.with(Stock::latest_price)` 是巢狀的 eager loading：先一次查出所有持股的股票，再一次查出這些股票的最新股價。三張表，三個查詢，不管有幾筆持股都一樣。

只寫 `.with(Holding::stock)` 的話，第 14 天看過的 panic 又會出現（見「常見錯誤」）。

### 4. 模板拿得到市值：`#[serde(flatten)]`

`Holding` 沒有 `value` 這個欄位，模板又想寫 `position.value` 和 `position.quantity`。包一層：

```rust
#[derive(Serialize)]
struct Position {
    value: i64,
    #[serde(flatten)]
    holding: Holding,
}
```

`flatten` 把 `holding` 的欄位攤平到 `Position` 這一層，所以模板裡 `position.quantity`、`position.stock.code` 和 `position.value` 都可以直接用。

### 5. 損益

```rust
let cash = user.cash;
let reserved: i64 = orders.iter().map(|order| order.reserved).sum();
let value: i64 = holdings.iter().map(|position| position.value).sum();

profit => cash + reserved + value - market::STARTING_CASH,
```

為什麼要加 `reserved`？下單時錢已經從 `cash` 扣掉了（第 18 天），但委託還沒成交，錢還是你的。不加的話，每下一筆買單，損益就憑空少一截。

### 6. 登入後的首頁：`auth::page(home)`

第 17 天用 `#[laravel::auth::page(login)]` 告訴 Laravel 登入頁在哪裡。`home` 是另一頭：已經登入的人打開登入頁或註冊頁（`RedirectIfAuthenticated`），要帶他去哪裡。

```rust
#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<View> {
```

沒有標 `home` 時，登入的人打開 /login 會被帶回網站首頁 `/`；標了以後，改成帶到 /dashboard。

標在 `src/bin/` 裡的 handler 上，還要讓 Laravel 去這個檔案找：

```rust
    app::base()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .with_auth(|auth, _| {
            auth.discover(env!("CARGO_CRATE_NAME"));
        })
        .run()
```

跟第 12 天讓 `#[command]` 在 `src/bin/` 裡也找得到的 `services.discover` 是同一個道理，只是這次是 `auth.discover`。`src/` 裡的不用這一行。

明天的 `src/` 會把資產頁搬進去，登入、註冊完也改成到資產頁。

## 對照 trade-system

`src/http/handlers/dashboard.rs` 跟題 2 幾乎一樣，多了市場（台股、美股分開看）：

```rust
#[laravel::auth::page(home)]
pub async fn show(
    Authenticated(mut user): Authenticated<User>,
    Query(query): Query<MarketQuery>,
) -> laravel::Result<Page> {
    let market = query.market();

    if market == Market::Tw && actions::orders::follow(&user).await? > 0 {
        user.refresh().await?;
    }

    let holdings: Vec<Position> = user
        .holdings()
        .has_where(Holding::stock, Stock::market.eq(market))
        .with(Holding::stock.with(Stock::latest_price))
        .order_by(Holding::id)
        .get()
        .await?
        .into_iter()
        .map(|holding| Position {
            value: holding.value(),
            holding,
        })
        .collect();
```

`actions::orders::follow` 用即時行情先撮合盤中的委託，不在這門課的範圍。它回傳 `Page`（Inertia + React 的畫面），我們回傳 `View`（第 11 天的模板），資料是同一份。

`value` 寫成 `Holding` 的方法（`src/models/holding.rs`）：

```rust
impl Holding {
    /// What the shares are worth at the latest close in their market's money, once `stock.latest_price` is loaded.
    pub fn value(&self) -> i64 {
        self.stock
            .latest_price
            .as_ref()
            .map(|price| self.stock.market.value(&price.close, self.quantity))
            .unwrap_or(self.cost)
    }
}
```

## 常見錯誤

### 只載入一層

把題 1 的 `.with(Holding::stock.with(Stock::latest_price))` 換成 `.with(Holding::stock)`，編譯會過，打開資產頁是 500，終端機印出：

```text
Stock::latest_price isn't loaded; add `.with(Stock::latest_price)` to the query
```

訊息說加 `.with(Stock::latest_price)`，但我們查的是持股，要加在 `Holding::stock` 後面：`Holding::stock.with(Stock::latest_price)`。

### 標了 `home` 卻沒有效果

`#[laravel::auth::page(home)]` 寫在 `src/bin/q2.rs`，卻少了 `auth.discover(...)`。不會有任何錯誤訊息，登入的人打開 /login 一樣被帶到 `/`，像是沒標一樣。我試的時候就是這樣。

### 損益沒加 `reserved`

不會有錯誤訊息。小明有一筆等待中的 2881 買單，保留了 89,126 元；少加這一項，他的損益會從 +4,332 變成 −84,794。

## 題目

先多做一點交易，讓資產頁有東西看（用網站下單）：

1. 小明：2603 限價 56 買 1,000 股、0099 限價 63 買 2,000 股。
2. 匯入 `practice-3.csv` 當成 2026-12-17：`cargo run --bin q1 -- prices:import --file ../data/practice-3.csv --date 2026-12-17`，兩筆都成交（2603 用開盤價 55.6，0099 用限價 63）。
3. 小明再下一筆 2881 限價 89 買 1,000 股，先不要撮合，讓它等著。

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1`，登入後打開 <http://127.0.0.1:8000/dashboard> | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2`，登入後打開 <http://127.0.0.1:8000/dashboard> | `cargo run --example q2` |

### 題 1：持股和市值

```text
持股
股票            股數    成本      市值
2301 小島半導體   500     492,701   492,500
2603 藍鯨航運     1,000   55,679    56,700
0099 練習台灣五十 2,000   126,179   125,600
```

市值用 12-17 的收盤價：2301 是 985 × 500，2603 是 56.7 × 1,000，0099 是 62.8 × 2,000。

### 題 2：資產總覽

小明：

```text
現金 240,406　委託保留 89,126　股票市值 674,800　損益 4,332

等待中的委託
2881 千里金控  買進 1,000 股 @ 89.00  2026-12-15
```

小美（全部賣掉了）：

```text
現金 1,014,179　委託保留 0　股票市值 0　損益 14,179
還沒有持股。
沒有等待中的委託。
```

登入以後：

| 打開 | 參考解答 | 沒標 `home` 的時候 |
| --- | --- | --- |
| /login | 302 到 /dashboard | 302 到 / |
| /register | 302 到 /dashboard | 302 到 / |

沒登入打開 /dashboard，一樣是 302 到 /login。

## 小結

- 市值用最新收盤價，沒有股價時用成本。
- 巢狀 eager loading：`.with(Holding::stock.with(Stock::latest_price))`。
- `#[serde(flatten)]` 讓包起來的結構在模板裡攤平。
- 損益 = 現金 + 委託保留 + 市值 − 一開始的錢。
- `auth::page(home)` 是登入後的首頁；寫在 `src/bin/` 要 `auth.discover`。

## 延伸閱讀

- Laravel for Rust 文件：`docs/model-relationships.md`（Nested eager loading）、`docs/authentication.md`（Marking pages）、`docs/views.md`
