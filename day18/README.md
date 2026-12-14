# Day 18｜下單：檢查錢和股票，送出委託

[← Day 17](../day17/README.md)｜[課程總覽](../README.md)｜[Day 19 →](../day19/README.md)

> 第三週：會員和下單　·　預計 1 小時

## 今天的目標

- 認識兩張新的表：委託 `orders` 和持股 `holdings`。
- 試算要登入，而且會看使用者的現金和持股夠不夠。
- 算出「下一個交易日」，把委託存起來，買進時先保留現金。

## 生活小故事：先付訂金的訂位

小美要訂一家很難訂的餐廳。打電話過去，店員先問：「請問是會員嗎？」報了會員編號，店員看看她的訂金帳戶：「您的儲值金夠付這次的訂金。」

店員還說：「今天的訂位已經截止了，最早可以幫您排明天。」掛電話前，店員先從儲值金扣掉訂金，寫在訂位本上：「小美，明天晚上，四位，訂金已收」。真的去吃飯時，多收的再退回來。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 請問是會員嗎 | `#[validate(authenticated)]`、`Authenticate` |
| 儲值金夠不夠 | `NewOrder::check` 比對 `user.cash` |
| 今天截止了，排明天 | `next_trade_date()` |
| 先扣訂金 | `user.add_cash(-reserved)` |
| 寫在訂位本上 | `create!(Order { ... })` |

## 原理

### 1. 開始之前：兩張新表

`database/migrations/` 多了兩個檔：

- `orders`：一筆委託。誰（`user_id`）、哪支股票、買或賣（`side`）、限價、股數、先保留的現金（`reserved`）、交易日（`trade_date`）、狀態（`status`，一開始是 `pending`）。成交以後的欄位（`filled_price`、`amount`、`fee`、`tax`、`settled_on`）第 22 天才會用到。
- `holdings`：使用者手上的股票。買進成交後才會有，所以今天都是空的。

`src/models/` 也多了 `Order`、`Holding`，`User` 多了兩個關聯和兩個方法：

```rust
    #[has_many]
    pub orders: HasMany<Order>,
    #[has_many]
    pub holdings: HasMany<Holding>,
```

- `add_cash(amount)`：現金加上 `amount`，負數就是扣掉。裡面是 `update!(user { cash += amount })`，資料庫和 `user.cash` 會一起改。
- `sellable(stock)`：持有的股數，扣掉等待中的賣出委託已經占用的股數。

先跑遷移：

```text
$ cargo run --bin q1 -- migrate
Migrating `2026_12_15_000200_create_orders_table`...
Migrating `2026_12_15_000300_create_holdings_table`...
2 migrations ran.
```

### 2. 換掉已經有的路由：`app::base()`

今天的練習要把股票頁「換成」新的寫法。可是 `app::configure()` 已經註冊了 `/stocks/{stock}`，練習檔再註冊一次，網站會開不起來（看「常見錯誤」）。所以 `src/app.rs` 多了一個 `app::base()`：設定都一樣，只是還沒有路由。路由也拆成幾組，練習可以只拿需要的：

```rust
fn routes(route: &mut Router) {
    route.get("/", app::http::handlers::welcome::show);
    app::routes::web::members(route);

    route.middleware(Authenticate).group(|route| {
        route.get("/stocks", app::http::handlers::stocks::index);
        route.get("/stocks/{stock}", stocks::show);
        route.post("/order-previews", order_previews::store);
    });
}
```

股票和下單都放進 `Authenticate`，跟 trade-system 一樣：沒登入的人連股票頁都看不到，會被帶去登入。

### 3. 用使用者的錢和股票檢查

```rust
let charges = stock.charges(self.side, &self.price, self.quantity);
let cost = charges.cost();

match self.side {
    Side::Buy if cost > user.cash => invalid!(quantity => format!("現金不足，含手續費需要 {} 元。", market::format_twd(cost))),
    Side::Sell if self.quantity > user.sellable(stock).await? => invalid!(quantity => "可以賣的股數不足。"),
    _ => Ok(charges),
}
```

`match` 的分支可以加 `if`（叫 match guard）。`invalid!` 會直接結束函式，所以三個分支的型別對得起來。錯誤訊息一樣出現在「股數」旁邊。

表單也從 `#[validate(anyone)]` 改成 `#[validate(authenticated)]`：沒登入的人送不進來。

### 4. 下一個交易日：一定要用台北時間

```rust
pub fn next_trade_date() -> laravel::Result<Date> {
    let now = laravel::now().in_tz(market::TIMEZONE)?;
    let mut date = now.date();

    if now.time() >= market::OPENS_AT {
        date = date.tomorrow()?;
    }

    while date.is_weekend() {
        date = date.tomorrow()?;
    }

    Ok(date)
}
```

迷你交易系統只用收盤後的股價撮合，所以規則很簡單：9 點開盤以前送的，用今天的股價；開盤以後送的，等下一個交易日。遇到週六、週日往後跳。系統不知道國定假日，假日的委託會等到下一次有股價的那天。

`laravel::now()` 是一個時間點，`.in_tz("Asia/Taipei")` 才是「台北牆上的時鐘」。少了 `in_tz`，`.date()` 和 `.time()` 會用 UTC：台北早上 7 點是 UTC 前一天晚上 11 點，日期就差了一天。這種錯不會編譯失敗，只會算錯日子。

### 5. 送出：先保留，再存下來

```rust
pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewOrder>) -> laravel::Result<Redirect> {
    let Authenticated(mut user) = user;
    let stock = form.stock().await?;
    let charges = form.check(&user, &stock).await?;

    let reserved = match form.side {
        Side::Buy => charges.cost(),
        Side::Sell => 0,
    };

    user.add_cash(-reserved).await?;

    let order = create!(Order {
        user: &user,
        reserved,
        trade_date: next_trade_date()?,
        ..form
    })
    .await?;
```

- 試算和送出是兩個請求，中間錢可能已經花掉了，所以送出時要再 `check` 一次。
- `Authenticated<User>` 是 `pub struct Authenticated<U>(pub U)`，`let Authenticated(mut user) = user;` 把裡面的 `User` 拿出來，才能改它的現金。
- 買進用限價算出要付的錢，先從現金扣掉，記在 `reserved`。成交價比限價好的話，第 22 天會退回差額。
- `#[laravel::input(fills = Order)]` 讓 `NewOrder` 的四個欄位可以用 `..form` 填進 `Order`。表單只能寫這四個欄位：就算有人在表單裡多送 `status=filled&reserved=0&user_id=2`，也會被丟掉。

確認畫面是一張全部藏起來的表單（`<input type="hidden">`），把試算過的四個欄位原樣送到 `orders::store`。

## 對照 trade-system

trade-system 的 `src/http/handlers/orders.rs` 的 `store` 骨架一樣：再檢查一次、保留現金、`create!` 委託。它多了幾件事：

```rust
    let order = db::transaction(async |_| {
        let mut user = User::lock(user.id).await?;
        let charges = form.check(&user, &stock).await?;

        let reserved = match form.side {
            Side::Buy => charges.cost(),
            Side::Sell => 0,
        };

        user.add_cash(stock.market, -reserved).await?;

        let order = create!(Order {
            user: &user,
            reserved,
            trade_date: Order::next_trade_date(stock.market)?,
            ..form.clone()
        })
        .await?;
```

- 包在 `db::transaction` 裡，還用 `User::lock` 鎖住使用者。這是明天的主題。
- 有台股和美股兩個市場，現金和交易日都看 `stock.market`。
- 開了即時報價的話，價格到了會馬上成交。

它的 `next_trade_date` 也是先 `in_tz`，再比時間、跳過週末：

```rust
    pub fn next_trade_date(market: Market) -> laravel::Result<Date> {
        let now = laravel::now().in_tz(market.timezone())?;
```

## 常見錯誤

### 同一個網址註冊兩次

練習檔用 `app::configure()` 再加自己的股票頁：

```text
$ cargo run --bin q1
the application's routes are invalid:
  - `GET /stocks` is registered twice: by app::http::handlers::stocks::index and by app::http::handlers::stocks::index
  - `GET /stocks/{stock}` is registered twice: by app::http::handlers::stocks::show and by q1::stocks::show
  - `POST /order-previews` is registered twice: by app::http::handlers::order_previews::store and by q1::order_previews::store
```

換成 `app::base()`，路由自己寫。

### `Authenticated<User>` 不能直接改

```text
error[E0596]: cannot borrow data in dereference of `laravel::auth::Authenticated<app::models::User>` as mutable
   --> src/main.rs:164:9
    |
164 |         user.add_cash(-reserved).await?;
    |         ^^^^ cannot borrow as mutable
    |
    = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `laravel::auth::Authenticated<app::models::User>`
```

`Authenticated` 只借你看。先 `let Authenticated(mut user) = user;` 拿出 `User`。

### `create!` 少了欄位

忘了 `..form`：

```text
error[E0080]: evaluation panicked: can't create a `Order` without `stock` (or `stock_id`), `side`, `price`, and `quantity`
    --> src/main.rs:167:29
     |
 167 |         let order = create!(Order {
     |                             ^^^^^ evaluation of `orders::store::{closure#0}::_` failed inside this call
```

錯誤訊息把少的欄位都列出來了，而且是在編譯的時候，不是存進資料庫才發現。

### 忘了 `migrate`

今天多了兩張表。沒跑 `migrate` 就打開股票頁，`sellable` 查不到 `holdings` 表，錯誤畫面最上面是 `Table 'passion.holdings' doesn't exist`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1`，登入後打開 <http://127.0.0.1:8000/stocks/2301> | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2`，登入後打開 <http://127.0.0.1:8000/stocks/2301> | `cargo run --example q2` |

用第 17 天註冊的帳號登入。新帳號有 1,000,000 元。

### 題 1：下單前先登入，再看看錢夠不夠、股票夠不夠

參考解答：

| 做的事 | 結果 |
| --- | --- |
| 沒登入打開 `/stocks/2301` | 被帶到 `/login` |
| 登入後打開 `/stocks/2301` | 「現金 1,000,000 元，可以賣 0 股。」 |
| 買進 985 元 × 2,000 股 | 「現金不足，含手續費需要 1,972,807 元。」 |
| 買進 985 元 × 1,000 股 | 試算結果：要付 986,403 元 |
| 賣出 985 元 × 1,000 股 | 「可以賣的股數不足。」（還沒有持股） |

### 題 2：送出委託

參考解答（在台北時間 12 月 14 日星期一下午送出，所以交易日是隔天）：

| 做的事 | 結果 |
| --- | --- |
| 買進 985 元 × 1,000 股，按試算 | 確認委託：先保留 986,403 元，交易日 2026-12-15，下面有「送出委託」 |
| 按「送出委託」 | 「委託已送出，2026-12-15 開盤後用當天的股價撮合。」，現金變成 13,597 元 |
| 再送一次同樣的委託 | 「現金不足，含手續費需要 986,403 元。」 |
| 6201 買進 8.02 元 × 100 股，表單多塞 `status=filled&reserved=0&user_id=2&trade_date=2020-01-01` | 照樣是等待中、保留 803 元、交易日 2026-12-15，多塞的欄位都被丟掉；現金剩 12,794 元 |

看看資料庫：

```text
mysql> select id, user_id, side, price, quantity, reserved, trade_date, status from orders;
1	1	buy	985.00	1000	986403	2026-12-15	pending
2	1	buy	8.02	100	803	2026-12-15	pending
```

你送出的日子不一樣，交易日也會不一樣：平日 9 點以前是當天，9 點以後是下一個平日。

## 小結

- 新的 `orders`、`holdings` 兩張表，`User` 多了 `add_cash` 和 `sellable`。
- 要換掉已經有的路由時用 `app::base()`，同一個網址不能註冊兩次。
- `match` 加 `if` 可以一次寫完「買進看錢、賣出看股票」。
- 日期和時間先 `in_tz(market::TIMEZONE)` 再拿，不然會差一天。
- `fills = Order` 加 `..form`：表單只能寫你允許的欄位。

## 延伸閱讀

- Laravel for Rust 文件：`docs/validation.md`（fill structs）、`docs/models.md`、`docs/time.md`、`docs/routing.md`
