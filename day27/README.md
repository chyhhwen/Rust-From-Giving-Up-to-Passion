# Day 27｜測試：讓電腦替你按一遍

[← Day 26](../day26/README.md)｜[課程總覽](../README.md)｜[Day 28 →](../day28/README.md)

> 第四週：結算、排程和測試　·　預計 1 小時

## 今天的目標

- 用 `#[laravel::test]` 寫測試：不用開瀏覽器，就能送請求、看回應。
- 每個測試有自己的空資料庫：用 factory 造出需要的會員、股票、股價和委託。
- 測試網站（註冊、要登入的頁面、資產頁）和不經過網站的結算。

到昨天為止，每個功能都是你開瀏覽器按一遍、看終端機輸出確認的。改了第 23 天的結算，第 18 天的下單還對不對？只能再按一遍。今天把「按一遍」寫成程式，`cargo test` 幾秒鐘全部重按。

## 生活小故事：開店前的檢查表

小美開了一家早餐店，每天開店前，阿傑照著一張檢查表走一遍：

- 每一項都從**乾淨的桌面**開始：上一項用過的盤子收掉，才不會互相影響。
- 要試「客人點兩份蛋餅」，不用等真的客人來：阿傑自己扮客人，點了就看出餐對不對。
- 要試「打烊後結帳」，不用真的營業一整天：桌上擺好幾張寫好的單子，直接結帳，看金額對不對。
- 擺單子的時候，沒寫的欄位用預設值：「一份蛋餅、外帶、45 元」。這次要試的那一欄才特別寫。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 檢查表的一項 | 一個 `#[laravel::test]` 函式 |
| 乾淨的桌面 | 每個測試一個資料庫，做完就 rollback |
| 阿傑扮客人點餐 | `app.post("/register").form(...)`、`.acting_as(&user)` |
| 看出餐對不對 | `.assert_redirect_to(...)`、`.assert_view_has(...)` |
| 擺好寫好的單子 | `create!(Order::factory() { ... })` |
| 沒寫的欄位用預設值 | factory 的 `definition` |
| 直接結帳 | 直接呼叫 `orders::settle(TODAY)` |

## 原理

### 1. 今天 `src/` 的變動

第 26 天的題 1、題 2 搬進了 `src/`：

- `prices::download` 和 `prices::SOURCE` 在 `src/actions/prices.rs`。
- `prices:import` 的 `--file` 可以不給，不給就下載。
- `src/console/mod.rs` 有每天下載股價的排程，跟第 26 天題 2 一樣。

測試要用的：

- `src/testing.rs`：測試用的 application。
- 每個模型都有 factory（`User::factory()`、`Stock::factory()`……）。
- `.env.testing`：測試用的資料庫設定。
- `Cargo.toml` 讓 `examples/q1.rs`、`examples/q2.rs` 用 `cargo test --example` 跑。今天的參考解答是測試，不是網站。

### 2. 一個測試長什麼樣

測試放在 `tests/` 資料夾，每個 `.rs` 檔是一組：

```rust
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok().assert_see("迷你交易系統");
}
```

- `#[laravel::test]`：參數要 `Application`，它就幫你建一個全新的網站給這個測試用。
- `app.get("/")`：送一個 GET 請求，經過跟瀏覽器一樣的路由、middleware 和 handler，但不用真的開伺服器。
- `.assert_ok()`：狀態碼要是 200；`.assert_see("迷你交易系統")`：頁面裡要有這幾個字。不對就讓測試失敗。

`cargo test --test q1` 跑 `tests/q1.rs`；只寫 `cargo test`，全部跑。

### 3. 測試用的設定：`src/testing.rs` 和 `.env.testing`

```rust
/// 給測試用的 application：讀 `.env`，但改用記憶體當快取和 session，每個測試有自己的資料庫。
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("BCRYPT_ROUNDS", "4"),
            ("CACHE_STORE", "memory"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
        ])
        .refresh_database()
}
```

- `#[laravel::test]` 會呼叫 `app::testing::create()`，所以這個檔案一定要叫 `src/testing.rs`，`lib.rs` 裡要有 `pub mod testing;`。
- `BCRYPT_ROUNDS=4`：密碼雜湊算得比較隨便，測試才快。只在測試這樣做。
- `CACHE_STORE=memory`：快取不寫進資料庫（第 25 天改成 `database` 的那個），測試之間不會互相看到。
- `refresh_database()`：每個測試一個乾淨的資料庫。

有 `.env.testing` 時，測試讀它，**不讀** `.env`：

```ini
APP_ENV=testing
APP_DEBUG=true
DB_CONNECTION=mysql
DATABASE_URL=mysql://root@127.0.0.1/passion_testing
```

Laravel 會照這個名字建 `passion_testing_1`、`passion_testing_2`……，同時跑的測試各用一個。我跑完兩個題目，MySQL 裡多了 `passion_testing_1` 到 `passion_testing_4`。練習用的 `passion` 一筆都沒動，裡面還是小明和小美兩個人。

每個測試在一個 transaction 裡跑，最後 rollback，所以下一個測試又是空的。要注意的是 id：rollback 不會把自動編號倒回去，不要寫「這筆委託的 id 是 1」。

### 4. Factory：造假資料

資料庫是空的，測試要什麼就自己造。`create!` 第 13 天就用過，factory 讓你不用每個欄位都寫：

```rust
/// 測試用的委託：限價 100 買 1,000 股，保留 100,142 元，交易日是今天。（第 27 天）
#[factory(Order)]
pub struct OrderFactory;

impl OrderFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Order> {
        create!(Order {
            user: User::factory(),
            stock: Stock::factory(),
            side: Side::Buy,
            price: Decimal::from(100),
            quantity: 1_000,
            reserved: 100_142,
            trade_date: laravel::time::today(),
        })
    }

    /// 改成賣單：賣單不保留現金。
    pub fn sell(self) -> Self {
        self.state(|order, _| order.side(Side::Sell).reserved(0))
    }
}
```

- `Order::factory().create().await?`：照 `definition` 造一筆委託。`user: User::factory()` 表示順便造一個會員，股票也是。
- 這個測試在乎的欄位才寫出來，其他的用預設值：

```rust
create!(Order::factory() { user: &user, stock: &stock, price: decimal("103"), reserved: 103_146, trade_date: TODAY })
```

- `Faker` 給隨機的資料：`User` 的 factory 用 `fake.name()` 和 `fake.unique().email()`，`unique` 保證同一個測試裡的電子郵件不重複（users.email 是 unique）。
- `Order::factory().sell()` 是一個「狀態」：在預設值上再改幾個欄位。

### 5. 測網站：表單、登入、看模板拿到什麼

```rust
let response = app
    .post("/register")
    .form([
        ("name", "小明"),
        ("email", "Ming@Example.com"),
        ("password", "password123"),
        ("password_confirmation", "password123"),
    ])
    .await;

response
    .assert_redirect_to(route!(dashboard::show)?)
    .assert_authenticated();
app.assert_database_has("users", json!({ "email": "ming@example.com", "cash": 1_000_000 }))
    .await;
```

- `.form([...])` 就是瀏覽器送出的表單。不用自己帶第 16 天的 CSRF token：這個測試沒帶，註冊照樣成功。
- `route!(dashboard::show)?` 算出資產頁的網址，不用寫死 `/dashboard`。
- `assert_database_has`：users 表裡有一列，這兩個欄位是這兩個值。電子郵件存成小寫，是第 17 天的 `#[transform(lowercase)]`。

要登入才能看的頁面，用 `acting_as`，不用真的送一次登入表單：

```rust
app.get("/dashboard")
    .acting_as(&user)
    .await
    .assert_ok()
    .assert_view_has("cash", 800_000)
    .assert_view_has("profit", 2_142);
```

`assert_view_has` 看的是 handler 交給模板的資料（第 24 天的 `data! { cash, reserved, value, profit, ... }`），比在 HTML 裡找「800,000」準確。

### 6. 測結算：不經過網站

結算沒有網址，它是 `prices:import` 裡呼叫的函式。直接呼叫，再看資料庫：

```rust
const TODAY: Date = date(2026, 12, 2);

orders::settle(TODAY).await?;

order.refresh().await?;
assert_eq!(order.status, OrderStatus::Filled);
assert_eq!(order.filled_price, Some(decimal("100.00")));
```

- `TODAY` 寫死：交易日、股價的日期都用它，不管哪天跑，結果都一樣。
- `order` 是結算**之前**從資料庫讀出來的。`settle` 改的是資料庫裡那一列，`order` 這個變數不會自己變，要 `refresh()` 重讀一次。
- 一般的檢查用 Rust 本來的 `assert_eq!`。
- 結算跑兩次，錢只退一次：這種「重跑也不會出事」的保證，用手按很難確認，寫成測試就一直都在。

## 對照 trade-system

trade-system 的 `tests/` 有 11 個檔案、87 個 `#[laravel::test]`。`tests/settlement.rs` 的開頭跟題 2 一樣：

```rust
const TODAY: Date = date(2026, 12, 2);

fn decimal(text: &str) -> Decimal {
    text.parse().unwrap()
}

/// Opens at 100, trades between 95 and 105, and closes at 102.
async fn traded_stock() -> laravel::Result<Stock> {
    let stock = Stock::factory().create().await?;
    create!(DailyPrice::factory() { stock: &stock, date: TODAY }).await?;

    Ok(stock)
}
```

差在 `orders::settle(Market::Tw, TODAY)` 多了市場。

`src/testing.rs` 多了幾行，把真的金鑰關掉，測試才不會去打富果和 Massive 的 API：

```rust
            // Live quotes stay off unless a test turns them on, so `.env`'s key never reaches 富果.
            ("FUGLE_API_KEY", ""),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            // Likewise for Massive, and a test that turns US stocks on doesn't wait between requests.
            ("MASSIVE_API_KEY", ""),
            ("MASSIVE_REQUESTS_PER_MINUTE", "0"),
```

trade-system 沒有 `.env.testing`，測試用 `.env` 的 `DATABASE_URL` 建編號的複本。我們多一個 `.env.testing`，是為了讓測試的資料庫名字一看就知道是測試用的。

## 常見錯誤

### 忘了 `acting_as`

```text
expected status 200 OK, got 302 Found
```

沒登入，`/dashboard` 把你帶去登入頁（302）。這個訊息很短，看到 302 先想：這頁是不是要登入？

### 忘了 `refresh()`

```text
assertion `left == right` failed
  left: Pending
 right: Filled
```

結算其實成功了，是你看的 `order` 還是結算前的樣子。

### 數字寫錯

把損益寫成 2,000：

```text
expected the view data `profit` to be 2000, but it's 2142
```

先確認是測試寫錯，還是程式錯。這次是測試：800,000 + 100,142 + 102,000 − 1,000,000 = 2,142。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo test --test q1` | `cargo test --example q1` |
| 題 2 | `cargo test --test q2` | `cargo test --example q2` |

還沒寫完時，`todo!()` 會讓那個測試失敗，例如題 1 一開始：

```text
test result: FAILED. 1 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
```

### 題 1：網站的測試

```text
test the_welcome_page_renders ... ok
test guests_are_sent_to_log_in ... ok
test people_can_register_and_start_with_a_million ... ok
test the_dashboard_adds_up_cash_orders_and_holdings ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
```

測試同時跑，印出來的順序每次可能不一樣。

### 題 2：結算的測試

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
```

想確定測試真的會抓到錯，可以故意改壞 `src/actions/orders.rs`，例如把退錢那行拿掉，再跑一次，看它失敗；看完記得改回來。

## 小結

- 測試放在 `tests/`，`#[laravel::test]` 給你一個全新的 `Application`。
- `.env.testing` 指定測試的資料庫；每個測試一份，做完 rollback。
- factory 造資料：預設值放在 `definition`，測試只寫它在乎的欄位。
- `app.get/post(...)`、`.acting_as(&user)`、`.assert_redirect_to`、`.assert_view_has`、`assert_database_has`。
- 不經過網站的程式直接呼叫，結果在資料庫，記得 `refresh()`。

## 延伸閱讀

- Laravel for Rust 文件：`docs/testing.md`（Writing tests、Configuring your tests、Acting as a user、Available assertions、Testing views、Testing the database）、`docs/factories.md`
