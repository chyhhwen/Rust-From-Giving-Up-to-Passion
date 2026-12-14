# Day 9｜第一個 Laravel 網站

[← Day 8](../day08/README.md)｜[課程總覽](../README.md)｜[Day 10 →](../day10/README.md)

> 第二週：把規則搬進 Laravel　·　預計 1 小時

## 今天的目標

- 看懂一個 Laravel for Rust 專案的資料夾，知道 `app::configure()` 在做什麼。
- 準備 `.env`、產生金鑰、啟動網站、列出路由。
- 寫第一個路由和 handler，從網址拿參數，必要時回應 404。

## 生活小故事：開一家店

小明決定把迷你交易系統開成一家「店」。開店要先想好三件事：

- **店的設定**：營業時間、收銀機的密碼。這些每家分店都不一樣，寫在一張不給客人看的紙上。
- **櫃台的指示牌**：「辦帳戶請到 1 號櫃台」、「查股票請到 2 號櫃台」。客人看牌子就知道去哪。
- **每個櫃台的店員**：客人走到櫃台，店員負責回答。

Laravel 也是這樣分的。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 不給客人看的設定紙 | `.env`（`APP_KEY`、`APP_ENV`、資料庫網址……） |
| 收銀機的密碼 | `APP_KEY`，用 `key:generate` 產生 |
| 櫃台指示牌 | 路由（`route.get("/hello", hello)`） |
| 櫃台店員 | handler（`async fn hello() -> ...`） |
| 開門營業 | `app::configure().run()` |

## 原理

### 1. 這週的資料夾長這樣

從今天開始，每天的資料夾都是一個 Laravel 專案：

```text
day09/
├── .env.example        設定檔的範本
├── Cargo.toml          [lib] name = "app"
├── src/
│   ├── lib.rs          迷你交易系統「到昨天為止」的樣子
│   ├── app.rs          configure()：把路由、資料庫、登入……接起來
│   ├── market.rs       第一週的時間和錢（today、format_twd……）
│   ├── models/         第一週的規則（StockKind、Side、Charges）
│   ├── routes/web.rs   路由
│   ├── http/handlers/  handler
│   └── bin/q1.rs       今天的練習
└── examples/q1.rs      參考解答
```

`src/` 底下是一個叫 `app` 的函式庫。Laravel 會用 `app` 這個名字去找程式碼（第 12 天的設定、第 14 天的指令都靠它），所以 `Cargo.toml` 裡一定要寫 `[lib] name = "app"`。第一週的答案已經搬進 `src/models/` 和 `src/market.rs`，練習裡用 `app::models::StockKind` 就拿得到。

每天的 `src/` 都會比前一天多一點：昨天的參考解答，今天就變成 `src/` 的一部分。到第 29 天，它就是完整的迷你交易系統。

### 2. `configure()` 和 `run()`

```rust
pub fn configure() -> ApplicationBuilder {
    Application::configure().with_routing(|routing, _| {
        routing.web(routes::web::routes).health("/up");
    })
}
```

`Application::configure()` 開始組裝網站，`with_routing` 登記路由。`.health("/up")` 是 Laravel 內建的「我還活著」頁面，部署時用來檢查網站有沒有在跑。

練習檔的 `main` 在這之上再加自己的路由，然後 `run()`：

```rust
fn main() -> ExitCode {
    app::configure()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
```

`with_routing` 可以呼叫好幾次，路由會疊加起來。`run()` 會啟動 tokio（第 8 天），再看命令列參數決定要做什麼：

| 指令 | 做什麼 |
| --- | --- |
| `cargo run --bin q1` | 沒有參數：啟動網站，在 `http://127.0.0.1:8000` |
| `cargo run --bin q1 -- route:list` | 列出所有路由 |
| `cargo run --bin q1 -- key:generate` | 產生 `APP_KEY`，寫進 `.env` |
| `cargo run --bin q1 -- list` | 列出所有指令 |

`--` 後面的東西會交給我們的程式，而不是給 cargo。

> Laravel for Rust 也有一個 `laravel` 命令列工具（`laravel dev` 會在你改程式時自動重新編譯）。這門課一律用 `cargo run`，少裝一樣東西。

### 3. `.env`：每台電腦不一樣的設定

Laravel 從**目前所在的資料夾**讀 `.env`，所以要在 `day09` 裡面執行：

```shell
cd day09
cp .env.example .env              # Windows：copy .env.example .env
cargo run --bin q1 -- key:generate
```

`.env.example` 的內容：

```text
APP_ENV=local
APP_DEBUG=true
APP_KEY=
DB_CONNECTION=mysql
DATABASE_URL=mysql://root@127.0.0.1/passion
```

- `APP_ENV=local`：在自己電腦上開發。沒寫的話 Laravel 當作 `production`，會比較嚴格（例如只回應正式網址的請求）。
- `APP_DEBUG=true`：出錯時顯示詳細的錯誤頁面。正式上線一定要關掉。
- `APP_KEY`：加密 session 和 cookie 用的金鑰，`key:generate` 會幫你填。**不要把 `.env` 放進 git**，課程最上層的 `.gitignore` 已經排除它了。
- 資料庫的兩行第 12 天才會用到。

之後每天都要做一次這兩個步驟（每天的資料夾有自己的 `.env`）。

### 4. 路由和 handler

```rust
fn routes(route: &mut Router) {
    route.get("/hello", hello);
}

async fn hello() -> laravel::Result<String> {
    let today = app::market::today()?;

    Ok(format!("你好！台北今天是 {today}。"))
}
```

handler 是一個 `async fn`，回傳值會變成回應：`&'static str` 和 `String` 會變成文字，`laravel::Result` 出錯時會變成 500 錯誤頁面（第 7 天看到的 `status: 500` 就是這個）。

### 5. 網址裡的參數

路由寫成 `/kinds/{code}`，handler 用 `Params` 拿到 `{code}` 那段：

```rust
async fn show(Params(code): Params<String>) -> laravel::Result<String> {
    let kind = StockKind::from_code(&code).or_abort(404)?;
    // ...
}
```

`Params<u64>` 會自動把文字轉成數字，轉不過就回應 404。`or_abort(404)` 把 `None` 變成「404 Not Found」，`?` 讓 handler 立刻回傳。`Router`、`Params`、`or_abort` 都來自 `laravel::prelude::*`。

## 對照 trade-system

trade-system 的 `src/app.rs` 也是一個 `configure()`，只是接了更多東西：

```rust
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}
```

`with_migrations`（第 12 天）、`with_auth`（第 17 天）、`with_middleware`（第 17 天）我們之後都會加上。`api` 和 `channels` 是 trade-system 給即時行情用的，`inertia` 是它用 React 做畫面的方式；迷你交易系統用 Laravel 內建的模板（第 11 天），比較好入門。

## 常見錯誤

### handler 回傳了不能當回應的東西

```rust
async fn hello() -> i64 {
    42
}
```

```text
error[E0277]: this function can't handle requests
   --> src/main.rs:10:25
    |
 10 |     route.get("/hello", hello);
    |           ---           ^^^^^ not a handler
    |           |
    |           required by a bound introduced by this call
    |
    = help: the trait `laravel::routing::Handler<_>` is not implemented for fn item `fn() -> impl std::future::Future<Output = i64> {hello}`
    = note: an argument that reads the request body, such as `Valid<T>`, `ValidRequest<T>`, `Json<T>` or `Request`, must be the last argument
    = note: every argument must be an extractor, such as `Inject<T>`, `Params<T>`, `Session` or `Auth<T>`, and the handler must be async and return a response
    = note: add `#[laravel::routing::debug_handler]` to the handler to see which part is wrong
```

數字不能直接當回應，改成回傳 `String`（`42.to_string()`）。錯誤訊息列出了 handler 的三個條件：參數都要是 extractor、要是 `async`、回傳值要能當回應。看不出哪裡錯時，照最後一行的建議在 handler 上加 `#[laravel::routing::debug_handler]`，編譯器會指出是哪一個部分。

### 忘了產生金鑰

`.env` 的 `APP_KEY=` 是空的，網站還是能啟動，但打開頁面會得到 500，終端機印出：

```text
ERROR request{... path=/hello route="/hello"}: laravel::errors: no application encryption key has been specified; run `cargo run -- key:generate` to create one
```

在我們的資料夾裡是 `cargo run --bin q1 -- key:generate`。

### 沒有 `.env`，或不在 `day09` 裡執行

沒有讀到 `.env` 時 `APP_ENV` 是 `production`，Laravel 只回應正式網址，所以 `127.0.0.1` 的每個請求都會得到 **400 Bad Request**。從課程最上層執行 `cargo run -p day09 --bin q1` 也會這樣，因為那裡沒有 `.env`。先 `cd day09`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |

兩題都是網站：執行後打開瀏覽器，看完按 Ctrl+C 停止，才能再跑下一個（同一時間只能有一個程式用 8000 埠）。

### 題 1：第一個路由

寫 `hello`。路由已經接好了。

參考解答：打開 <http://127.0.0.1:8000/hello>，看到

```text
你好！台北今天是 2026-12-14。
```

（日期是你執行的那天。）再跑 `cargo run --example q1 -- route:list`：

```text
Method         URI                Handler
GET|HEAD       /                  welcome::show
GET|HEAD       /hello             q1::hello
GET|POST|HEAD  /_workflow/resume  laravel::url::accept
```

`/` 來自 `src/`，`/hello` 來自練習檔，最後一條是 Laravel 內建的。

### 題 2：網址裡的參數

加上 `GET /kinds/{code}` 路由，寫 `show`。

參考解答：

| 打開 | 看到 |
| --- | --- |
| <http://127.0.0.1:8000/kinds/0050> | `0050：ETF，賣出時的證交稅是千分之 1。` |
| <http://127.0.0.1:8000/kinds/2301> | `2301：普通股，賣出時的證交稅是千分之 3。` |
| <http://127.0.0.1:8000/kinds/9105> | 404 Not Found 的錯誤頁面 |

## 小結

- 每天的資料夾是一個 Laravel 專案：`src/` 是到昨天為止的系統（函式庫名稱一定是 `app`），`src/bin/` 是今天的練習。
- `.env` 放每台電腦不同的設定；在專案資料夾裡執行；先 `key:generate`。
- 路由把網址對到 handler；handler 是 `async fn`，回傳文字或 `laravel::Result`；`Params` 拿網址參數，`or_abort(404)` 處理找不到。

## 延伸閱讀

- Laravel for Rust 文件：路由（`docs/routing.md`）、handler（`docs/handlers.md`）、設定（`docs/configuration.md`）。這些文件在套件原始碼裡，也可以在 [GitHub 上的 laravel/rust-framework](https://github.com/laravel/rust-framework/tree/0.x/docs) 閱讀。
