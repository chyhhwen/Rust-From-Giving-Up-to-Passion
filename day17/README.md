# Day 17｜會員：註冊、登入和只給會員看的頁面

[← Day 16](../day16/README.md)｜[課程總覽](../README.md)｜[Day 18 →](../day18/README.md)

> 第三週：會員和下單　·　預計 1 小時

## 今天的目標

- 建立 `users` 資料表和 `User` 模型，密碼雜湊後才存。
- 寫註冊、登入、登出，用 session 記住誰登入了。
- 用 `Authenticate` 和 `RedirectIfAuthenticated` 決定誰能進哪些頁面，用限流擋住猜密碼。

## 生活小故事：健身房的會員卡

小明去健身房辦會員。櫃台請他填名字、電子郵件，設一組密碼。櫃台不會把密碼抄在本子上，而是把它變成一串只能比對、不能還原的亂碼存起來；這樣就算本子被偷，小偷也不知道小明的密碼。

辦好以後，櫃台給他一張手環。之後進門只要刷手環，不用每次報名字和密碼。重訓區只有刷過手環的人能進；沒有手環的人走到重訓區門口，會被請到櫃台先登入，登入完再帶回重訓區。有人在櫃台一直報錯密碼，第五次以後櫃台就說：「請過一分鐘再試。」

| 故事裡 | Laravel 裡 |
| --- | --- |
| 會員資料本 | `users` 資料表、`User` 模型 |
| 密碼變成亂碼 | `Password` → `PasswordHash`（bcrypt） |
| 手環 | session cookie，`auth.login(&user)` |
| 刷手環才能進的重訓區 | `route.middleware(Authenticate)` |
| 請到櫃台登入，再帶回重訓區 | `#[laravel::auth::page(login)]`、`Redirect::intended` |
| 已經有手環就不用再辦 | `RedirectIfAuthenticated` |
| 錯五次請等一分鐘 | `rate_limit` |

## 原理

### 1. 開始之前：新的遷移

今天的 `database/migrations/` 多了 `0001_01_01_000000_create_users_table.rs`，建立 `users` 和 `sessions` 兩張表。`users` 有一欄 `cash`，預設 1,000,000：每個新會員都有一百萬元可以練習。

```text
$ cargo run --bin q1 -- migrate:status
Migration                                    Batch  Status
0001_01_01_000000_create_users_table                pending, out of order
2026_12_15_000000_create_stocks_table        1      ran
2026_12_15_000100_create_daily_prices_table  1      ran
$ cargo run --bin q1 -- migrate
Migrating `0001_01_01_000000_create_users_table`...
1 migration ran.
```

遷移照檔名排序。使用者的遷移用 `0001_01_01` 開頭，是 Laravel 的習慣，讓它永遠排在最前面。我們比較晚才加，所以是「out of order」（比已經跑過的還前面）。`migrate` 照樣會跑它，因為它沒有依賴後面的表。

`src/models/user.rs`：

```rust
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    /// 雜湊過的密碼。`serde(skip)` 讓它不會跑進模板或 JSON。
    #[serde(skip)]
    pub password: PasswordHash,
    ...
}
```

`#[derive(Authenticatable)]` 讓 `User` 可以拿來登入。`src/app.rs` 的 `with_auth` 說「用 session 記住登入的人，使用者存在 `User` 裡」。`src/http/middleware/mod.rs` 的 `share_user` 把登入的使用者交給每一個模板，版面上方才能顯示名字和「登出」。

### 2. 註冊：密碼不存明碼

```rust
#[validate(
    required.message("請輸入密碼。"),
    password.message("密碼至少要 8 個字元。"),
    confirmed.message("兩次輸入的密碼不一致。"),
    invalid = "密碼太長，請縮短一點。",
)]
password: Password,
```

- 型別是 `Password`，不是 `String`：印出來只會看到 `Password([redacted])`，也不會被 `old()` 帶回表單。bcrypt 只看前 72 個位元組，更長的密碼會變成 `invalid` 的那句「密碼太長，請縮短一點。」
- `confirmed` 會比對另一個叫 `password_confirmation` 的欄位。
- `create!(User { ..., password: &form.password })` 存進去的是雜湊值（`$2y$12$...` 開頭的 bcrypt）。資料庫被偷了也還原不出密碼。

電子郵件上有 `#[transform(lowercase)]`：`Ming@Example.com` 會先變成 `ming@example.com` 再驗證和存，登入時才不會因為大小寫不同而找不到人。`unique(User::email)` 擋住重複註冊。

### 3. 登入、登出

```rust
let Some(user) = auth.validate(&form.email, &form.password).await? else {
    invalid!(email => "電子郵件或密碼錯誤。");
};

auth.login(&user).await?;
```

`auth.validate` 用電子郵件找人、比對密碼雜湊，都對才回傳 `Some(user)`。錯的時候我們不說是「沒有這個帳號」還是「密碼錯」，免得別人拿登入頁試出誰在這裡有帳號。

`auth.login` 把使用者記在 session 裡；`auth.logout()` 清掉。登入、登出、註冊都是 POST，送的是表單內容，電子郵件和密碼不會出現在網址上。

### 4. 誰能進哪些頁面

```rust
route.middleware(RedirectIfAuthenticated).group(|route| {
    route.get("/register", registrations::create);
    ...
});

route.middleware(Authenticate).group(|route| {
    route.get("/account", account::show);
    route.post("/logout", sessions::destroy);
});
```

- `Authenticate`：沒登入的人進不來，被帶到登入頁。
- `RedirectIfAuthenticated`：已經登入的人不用再看註冊和登入頁，被帶回首頁。
- handler 收 `Authenticated<User>`，一定拿得到登入的使用者，不用自己檢查 `None`。

「帶到登入頁」要知道登入頁是哪一個，所以登入頁的 handler 要標記：

```rust
#[laravel::auth::page(login)]
pub async fn create() -> View {
```

被擋下來的人登入後，`Redirect::intended(stocks::index, ())` 會把他帶回原本要去的頁面（例如 `/account`）；直接來登入的，就去股票列表。

### 5. 限流：擋住猜密碼

```rust
let limit = Limit::per_minute(5);
let key = format!("login:{}|{}", login.email, login.request().ip());

if rate_limit::check(&key, limit).await?.is_err() {
    invalid!(email => "登入失敗次數過多，請稍後再試。");
}
```

同一個電子郵件從同一個 IP，一分鐘內錯 5 次，第 6 次起不管密碼對不對都先擋下來。錯一次 `hit` 記一筆，登入成功 `clear` 歸零。要拿到 IP 需要 `Request`，所以這裡用 `ValidRequest<Login>` 取代 `Valid<Login>`。

## 對照 trade-system

trade-system 的 `src/http/handlers/sessions.rs` 跟題 2 幾乎一樣，多了「記住我」：

```rust
    rate_limit::clear(&key).await?;
    auth.login(&user).remember(login.remember).await?;

    Ok(Redirect::intended(dashboard::show, ()))
```

勾了「記住我」，關掉瀏覽器再打開也還是登入狀態。登入後預設去「資產」頁（第 24 天做）。

它的 `src/routes/web.rs` 把幾乎所有頁面都放進 `Authenticate`，連股票列表也要登入才能看：

```rust
    route.middleware(Authenticate).group(|route| {
        route
            .get("/dashboard", dashboard::show)
            .with_head(Head::new().title("資產"));
        route.post("/logout", sessions::destroy);

        route.get("/stocks", stocks::index).with_head(Head::new().title("股票"));
```

我們先讓股票頁公開，明天下單的時候再把需要登入的部分包起來。

## 常見錯誤

### 被擋下來卻是 401，沒有帶去登入頁

```text
$ curl -s -o /dev/null -w "%{http_code}\n" http://127.0.0.1:8000/account
401
```

`Authenticate` 不知道登入頁在哪裡。檢查登入頁的 handler 有沒有 `#[laravel::auth::page(login)]`。寫在 `src/bin/` 的練習檔，還要在 `main` 加：

```rust
.with_auth(|auth, _| {
    auth.discover(env!("CARGO_CRATE_NAME"));
})
```

寫在 `src/` 裡的（`app` 這個函式庫）會自動找到，不用這行。

### `Valid<T>` 不是最後一個參數

```text
error[E0277]: this function can't handle requests
   --> src/main.rs:11:54
    |
 11 | fn routes(route: &mut Router) { route.post("/login", store); }
    |                                       ----           ^^^^^ not a handler
    |                                       |
    |                                       required by a bound introduced by this call
    |
    = help: the trait `laravel::routing::Handler<_>` is not implemented for fn item `fn(Valid<Login>, Auth<User>) -> impl Future<Output = &str> {store}`
    = note: an argument that reads the request body, such as `Valid<T>`, `ValidRequest<T>`, `Json<T>` or `Request`, must be the last argument
    = note: every argument must be an extractor, such as `Inject<T>`, `Params<T>`, `Session` or `Auth<T>`, and the handler must be async and return a response
```

`note` 說得很清楚：會讀 request body 的參數要放最後。改成 `store(auth: Auth<User>, Valid(form): Valid<Login>)`。

### 忘了 `migrate`

按下註冊，出現一整頁的錯誤畫面，最上面寫著：

```text
Table 'passion.users' doesn't exist (Connection: mysql, Driver: MySQL, SQL: select exists(select * from `users` where `email` = ?) as `exists`)
```

這是 `unique(User::email)` 去查 `users` 表，表卻還沒建。今天多了 `users` 表，要再跑一次 `cargo run --bin q1 -- migrate`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1`，打開 <http://127.0.0.1:8000/register> | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2`，打開 <http://127.0.0.1:8000/account> | `cargo run --example q2` |

### 題 1：註冊、登入、登出

參考解答：

| 做的事 | 結果 |
| --- | --- |
| 註冊：名字空白、電子郵件 `abc`、密碼 `short` | 「請輸入姓名。」「電子郵件格式不正確。」「密碼至少要 8 個字元。」 |
| 註冊：兩次密碼不一樣 | 「兩次輸入的密碼不一致。」 |
| 註冊：小明、`Ming@Example.com`、`password123` 兩次 | 到股票列表，上方顯示「歡迎，小明！你有 1,000,000 元可以練習。」，右上角是「小明」和「登出」 |
| 按登出 | 到登入頁，右上角變回「登入」「註冊」 |
| 再用 `ming@example.com` 註冊一次 | 「這個電子郵件已經註冊過了。」 |
| 登入：密碼錯 | 「電子郵件或密碼錯誤。」 |
| 登入：`MING@example.com`、`password123` | 登入成功（大寫被轉成小寫了） |

看看資料庫：

```text
mysql> select id, name, email, left(password, 7), cash from users;
1	小明	ming@example.com	$2y$12$	1000000
```

### 題 2：只有登入的人能看的頁面

參考解答：

- 沒登入打開 `/account`：被帶到 `/login`。登入後回到 `/account`，看到姓名、電子郵件和「現金 1,000,000 元」。
- 登入後打開 `/login`：被帶回首頁。
- 密碼連錯 5 次都是「電子郵件或密碼錯誤。」，第 6 次變成「登入失敗次數過多，請稍後再試。」，這時候就算密碼對了也一樣。等一分鐘就可以再登入。

## 小結

- 密碼用 `Password` 收、存成雜湊；電子郵件先轉小寫再存。
- `auth.validate` 比對帳號密碼，`auth.login`、`auth.logout` 管理登入狀態。
- `Authenticate` 保護頁面，`RedirectIfAuthenticated` 讓登入的人略過註冊和登入頁；登入頁要用 `#[laravel::auth::page(login)]` 標記。
- `Redirect::intended` 把人帶回原本要去的地方。
- 登入要限流，錯誤訊息不要透露帳號存不存在。

## 延伸閱讀

- Laravel for Rust 文件：`docs/authentication.md`、`docs/hashing.md`、`docs/rate-limiting.md`、`docs/middleware.md`、`docs/session.md`
