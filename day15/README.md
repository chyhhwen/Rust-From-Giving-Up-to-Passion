# Day 15｜股票列表：分頁、搜尋和網址裡的模型

[← Day 14](../day14/README.md)｜[課程總覽](../README.md)｜[Day 16 →](../day16/README.md)

> 第三週：會員和下單　·　預計 1 小時

## 今天的目標

- 把資料庫裡的股票做成網頁：列表、分頁、股票頁。
- 用網址裡的代號直接拿到 `Stock`（route model binding），找不到自動 404。
- 用 `#[laravel::query]` 讀搜尋條件，讓分頁的連結記得搜尋了什麼。

## 生活小故事：圖書館的書目查詢

阿傑在圖書館的書目查詢機前教小朋友找書。打「小王子」，螢幕列出十幾本，一頁放不下，所以下面有「1 2 3 下一頁」。按下一頁，結果還是「小王子」的，不會突然變成全館的書。點進其中一本，網址最後是書號，換個書號就是另一本書；打一個不存在的書號，畫面說「查無此書」。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 一頁放十本 | `.paginate(3)` |
| 「1 2 3 下一頁」 | `stocks.links`、`components/pagination.html` |
| 下一頁還是「小王子」 | `.with_query_string()` |
| 網址最後是書號 | `/stocks/{stock}` 加上 `route_key = "code"` |
| 查無此書 | 自動回 404 |
| 打的關鍵字 | `?q=小`、`StockFilters` |

## 原理

### 1. 開始之前

今天的 `src/` 多了昨天的成果：`src/actions/prices.rs` 的 `import`，和 `src/console/import_prices.rs` 的 `prices:import` 指令。跟第 9 天一樣先準備 `.env` 和金鑰，然後把五天的練習股價都匯入：

```text
cargo run --bin q1 -- prices:import --file ../data/practice-1.csv
cargo run --bin q1 -- prices:import --file ../data/practice-2.csv
cargo run --bin q1 -- prices:import --file ../data/practice-3.csv
cargo run --bin q1 -- prices:import --file ../data/practice-4.csv
cargo run --bin q1 -- prices:import --file ../data/practice-5.csv
```

每個都會印出「已匯入 2026-12-0X 的股價」。指令寫在 `src/` 裡，所以不用 `discover` 也找得到，`q1` 這個 bin 裡也能用。

### 2. 分頁

```rust
let stocks = Stock::query()
    .order_by(Stock::code)
    .with(Stock::latest_price)
    .paginate(3)
    .await?;
```

`paginate(3)` 從網址的 `?page=` 知道現在第幾頁，只查那一頁的 3 支，另外再查一次總共幾支，算出有幾頁。一定要 `order_by`，不然每次查詢的順序可能不一樣，同一支股票會出現在兩頁。

真正的系統一頁放 50 支。練習資料只有 8 支，所以用 3 才看得到分頁。

模板裡 `stocks.data` 是這一頁的股票，`stocks.links` 是頁碼連結，`components/pagination.html` 把它們畫出來。「Previous」「Next」是 Laravel 內建的英文字。

`.with(Stock::latest_price)` 是昨天學的預先載入：每支股票的最新股價一次抓回來，模板裡才能用 `stock.latest_price.close`。

### 3. 網址裡的模型

```rust
route.get("/stocks/{stock}", stocks::show);

pub async fn show(stock: Stock) -> laravel::Result<View> {
```

handler 的參數直接寫 `stock: Stock`，Laravel 會拿網址裡的 `{stock}` 去資料庫找。`Stock` 有 `#[model(route_key = "code")]`，所以是用代號找：`/stocks/2301` 就是 2301 小島半導體。找不到的 `/stocks/9999` 自動回 404，handler 裡不用寫任何檢查。

### 4. 搜尋條件

```rust
/// 股票列表的搜尋條件，從網址的 `?q=` 來。只有股票代號和名稱，不是個資，可以放在網址。
#[laravel::query]
#[derive(Serialize)]
pub struct StockFilters {
    #[default]
    #[validate(max_length(50))]
    q: String,
}
```

第 10 天用過 `#[laravel::query]`。那時候欄位是必填的，少了回 400。這次 `q` 有 `#[default]`，變成「寬鬆」的：沒填、填錯、或超過 50 個字，都當作空字串，整頁照常顯示所有股票，不會給使用者一個錯誤頁。搜尋頁就該這樣，舊的書籤和亂打的網址都能打開。

```rust
.filter(Stock::code.starts_with(&filters.q) | Stock::name.contains(&filters.q))
```

`|` 是「或」：代號開頭是 q，或名稱裡有 q。q 是空字串時兩個都成立，就是全部。

最後 `.with_query_string()` 讓分頁連結帶上目前的網址參數，第 2 頁是 `?q=2&page=2`，而不是只有 `?page=2`。

### 5. 什麼可以放在網址

搜尋股票用 GET，條件在網址裡，可以加書籤、可以分享。這沒問題，因為股票代號和名稱是公開的資料。

如果要搜尋的是人名、身分證號這類個資，就不該放在網址：網址會留在伺服器的存取紀錄和瀏覽器的歷史裡。那種查詢要用 POST，把條件放在表單的內容裡。第 16 天會開始用 POST 表單。

## 對照 trade-system

trade-system 的 `src/http/handlers/stocks.rs` 的 `StockFilters` 多了兩個條件：只看自選股、台股或美股。

```rust
#[laravel::query]
#[derive(Serialize)]
pub struct StockFilters {
    #[default]
    #[validate(max_length(50))]
    q: String,
    #[default]
    watched: bool,
    #[default]
    market: Market,
}
```

搜尋的寫法跟題 2 一樣：

```rust
        .filter(Stock::code.starts_with(&filters.q) | Stock::name.contains(&filters.q))
```

它用 Inertia 和 React 畫頁面（`inertia::render("stocks/Index", ...)`），我們用模板（`view("stocks.index", ...)`）。資料怎麼查、怎麼分頁都一樣，只有最後交給誰畫不同。第 30 天會再比較這兩種做法。

## 常見錯誤

### 模板裡的連結變成 id

```html
<a href="{{ route("stocks::show", stock) }}">{{ stock.code }}</a>
```

這樣寫，連結會是 `/stocks/2`（股票的 id），點下去是 404。模板裡的 `route` 把整個 `stock` 當成一般的資料，只會拿 `id`，不知道 `route_key = "code"`。要明確給代號：

```html
<a href="{{ route("stocks::show", stock.code) }}">{{ stock.code }}</a>
```

Rust 裡的 `route!(stocks::show, &stock)` 就沒有這個問題，它知道 `route_key`。

### 第 2 頁搜尋條件不見了

忘了 `.with_query_string()`，搜尋 `?q=2` 時分頁連結是：

```html
<a href="http://127.0.0.1:8000/stocks?page=2">2</a>
```

點下去就變成「全部股票的第 2 頁」。

### handler 的參數寫成參考

```text
error[E0277]: this function can't handle requests
   --> src/main.rs:4:80
    |
  4 | fn routes(route: &mut laravel::prelude::Router) { route.get("/stocks/{stock}", show); }
    |                                                         ---                    ^^^^ not a handler
    |
    = help: the trait `laravel::routing::Handler<_>` is not implemented for fn item `for<'a> fn(&'a Stock) -> impl std::future::Future<Output = std::string::String> {show}`
```

`show(stock: &Stock)` 不行，要 `show(stock: Stock)`：Laravel 從資料庫讀出一個新的 `Stock` 交給你，沒有別人借給你。

### 400 Bad Request

```text
HTTP/1.1 400 Bad Request
```

沒有 `.env`，或 `.env` 裡沒有 `APP_ENV=local`。每天的資料夾都要照第 9 天的步驟準備一次 `.env` 和金鑰。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1`，打開 <http://127.0.0.1:8000/stocks> | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2`，打開 <http://127.0.0.1:8000/stocks?q=小> | `cargo run --example q2` |

模板都寫好了，今天只寫 handler。

### 題 1：股票列表和股票頁

參考解答的 `/stocks` 第 1 頁（依代號排序，8 支分成 3 頁）：

| 代號 | 名稱 | 收盤價 | 漲跌 | 成交股數 | 日期 |
| --- | --- | --- | --- | --- | --- |
| 0099 | 練習台灣五十 | 62.65 | 0.15 | 10,418,000 | 2026-12-07 |
| 1216 | 好食食品 | 76.20 | 0 | 3,758,000 | 2026-12-07 |
| 2301 | 小島半導體 | 984.00 | 4.00 | 25,848,000 | 2026-12-07 |

下面是「« Previous 1 2 3 Next »」。點 2301 會到 `/stocks/2301`，列出 2026-12-07 到 2026-12-01 的五天股價。`/stocks/9999` 是 404。

### 題 2：搜尋股票

參考解答：

- `/stocks?q=小`：2301 小島半導體、6201 小確幸生技（名稱裡有「小」）。
- `/stocks?q=2`：2301、2302、2603 在第 1 頁，第 2 頁的連結是 `/stocks?q=2&page=2`，裡面是 2881。
- `/stocks?q=沒有`：表格顯示「找不到股票」。
- `/stocks?page=abc`：當作第 1 頁。
- q 超過 50 個字：當作沒有搜尋，列出全部。

## 小結

- `paginate(n)` 分頁，一定要搭配 `order_by`；`.with_query_string()` 讓頁碼連結記得搜尋條件。
- handler 參數寫 `stock: Stock`，Laravel 依 `route_key` 從網址找出模型，找不到自動 404。
- 有 `#[default]` 的 `#[laravel::query]` 欄位是寬鬆的：錯了就用預設值，不會讓搜尋頁壞掉。
- 公開資料的搜尋可以用 GET；個資的查詢條件不要放在網址。
- 模板裡的 `route` 要給代號 `stock.code`，不要給整個 `stock`。

## 延伸閱讀

- Laravel for Rust 文件：`docs/pagination.md`、`docs/routing.md`、`docs/models.md`（route model binding）、`docs/requests.md`（`#[laravel::query]`）、`docs/templates.md`（`route`）
