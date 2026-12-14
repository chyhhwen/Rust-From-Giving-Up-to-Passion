# Day 10｜查詢參數、JSON 和錯誤回應

[← Day 9](../day09/README.md)｜[課程總覽](../README.md)｜[Day 11 →](../day11/README.md)

> 第二週：把規則搬進 Laravel　·　預計 1 小時

## 今天的目標

- 用 `#[laravel::query]` 和 `Query<T>` 把網址的 `?side=buy&price=985` 讀成有型別的 struct。
- 用 `Json` 回傳 JSON，做一個「手續費試算」API。
- 分清楚 400、404、422，並且用 `invalid!` 回傳「哪個欄位錯了」。

## 生活小故事：點餐單

早餐店改用點餐單。客人在單子上勾「蛋餅」、填「2 份」、圈「不要辣」，交給櫃台。

阿傑收單時會遇到三種問題：

- 單子填得亂七八糟，份數寫「很多」：看不懂，退回去請客人重填。
- 點了菜單上沒有的東西：「我們沒有賣這個。」
- 單子看得懂、菜也有，但「蛋餅加起司加培根加泡菜加玉米」超過老闆規定的三種配料：「這樣不行，最多三種。」

三種都是「不能做」，但原因不同，客人該怎麼改也不同。網站回應的狀態碼就是在說是哪一種。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 點餐單上的欄位 | `#[laravel::query] struct ChargesQuery` |
| 看不懂，退回重填 | 400 Bad Request（`Query<T>` 自動處理） |
| 我們沒有賣這個 | 404 Not Found（`or_abort(404)`） |
| 看得懂，但不符合規定 | 422 Unprocessable Entity（`invalid!`） |
| 做好的餐點 | `Json(ChargesResponse { ... })` |

## 原理

### 1. 查詢參數變成 struct

```rust
#[laravel::query]
struct ChargesQuery {
    side: Side,
    code: String,
    price: Decimal,
    #[validate(min_value(1))]
    quantity: i64,
}

async fn charges(Query(query): Query<ChargesQuery>) -> laravel::Result<Json<ChargesResponse>> {
```

`?side=sell&code=2301&price=985&quantity=1000` 會變成 `ChargesQuery { side: Side::Sell, ... }`。文字會自動轉成欄位的型別：

- `Side` 是第一週的 enum，在 `src/models/order.rs` 加了 `#[derive(Enum)]` 和 `#[serde(rename_all = "snake_case")]`，所以網址寫 `buy`、`sell`。
- `Decimal` 從文字轉，不經過浮點數，一樣不會跑掉。
- `#[validate(min_value(1))]` 是驗證規則，第 16 天會看到更多。

沒有 `Option` 也沒有 `#[default]` 的欄位是必填的。少了、或轉不過去，Laravel 直接回應 400，handler 根本不會被呼叫。

### 2. 回傳 JSON

```rust
#[derive(Serialize)]
struct ChargesResponse {
    kind: StockKind,
    charges: Charges,
    total: i64,
}

Ok(Json(ChargesResponse { kind, charges, total }))
```

`Json` 包住任何實作 `Serialize` 的值，回應的內容就是 JSON，標頭也會設成 `application/json`。`Charges` 和 `StockKind` 在 `src/models/` 裡已經 `derive(Serialize)` 了。

### 3. API 路由

```rust
app::configure().with_routing(|routing, _| {
    routing.api(api);
})
```

`routing.api` 登記的路由，網址前面會自動加上 `/api`，所以 `route.get("/charges", ...)` 是 `/api/charges`。API 路由不使用 session 和 cookie，錯誤也一律回應 JSON。網頁（`routing.web`）出錯時則是回應錯誤頁面，或是帶著錯誤訊息跳回表單（第 16 天）。

### 4. 400、404、422

| 狀態碼 | 意思 | 誰負責 |
| --- | --- | --- |
| 400 Bad Request | 請求看不懂：少了參數、`side=hold`、`price=abc` | `Query<T>` 自動回應 |
| 404 Not Found | 要找的東西不存在 | `or_abort(404)` |
| 422 Unprocessable Entity | 看得懂，但不符合規則 | `invalid!(欄位 => 訊息)` |

`invalid!` 會立刻從函式回傳一個錯誤，並且指明是哪個欄位：

```rust
fn check(query: &ChargesQuery, kind: StockKind) -> laravel::Result<()> {
    let tick = kind.tick(&query.price);

    if !(&query.price / &tick).is_integer() {
        invalid!(price => format!("這個價位的價格要是 {tick} 元的倍數。"));
    }

    Ok(())
}
```

`invalid!` 要 `use laravel::validation::invalid;`。它只能用在回傳 `laravel::Result` 的函式裡。

### 5. 用瀏覽器或 curl 試

GET 請求直接在瀏覽器網址列打就好，瀏覽器會把 JSON 排版好顯示。想看狀態碼的話，用 curl：

```shell
curl -i "http://127.0.0.1:8000/api/charges?side=sell&code=2301&price=985&quantity=1000"
```

`-i` 會印出狀態碼和標頭。網址有 `&`，要用引號包起來。

## 對照 trade-system

trade-system 的 `src/routes/api.rs` 很短，只有一個版本資訊和「其他都 404」：

```rust
pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.fallback(async || laravel::abort(404));
}
```

`#[laravel::query]` 則用在網頁的搜尋條件，例如 `src/http/handlers/stocks.rs`（第 15 天會寫）：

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

題 2 的三個檢查，trade-system 在送出委託時做（`src/http/handlers/orders.rs`，第 18 天會寫），錯誤訊息一字不差：

```rust
        let tick = stock.tick(&self.price);

        if !(&self.price / &tick).is_integer() {
            invalid!(price => format!("這個價位的價格要是 {tick} 元的倍數。"));
        }

        if stock.market == Market::Tw && self.quantity > 1_000 && self.quantity % 1_000 != 0 {
            invalid!(quantity => "超過 1,000 股時要是 1,000 的倍數，零股請另外下單。");
        }
```

## 常見錯誤

### 忘了 `use serde::Serialize`

```text
error: cannot find derive macro `Serialize` in this scope
  --> src/main.rs:11:10
   |
11 | #[derive(Serialize)]
   |          ^^^^^^^^^
```

`derive(Serialize)` 來自 `serde`，要 `use serde::Serialize;`。這個資料夾的 `Cargo.toml` 已經有 `serde` 了。

### 網址的 `&` 沒有加引號

```shell
curl -i http://127.0.0.1:8000/api/charges?side=sell&code=2301&price=985&quantity=1000
```

終端機會把 `&` 當成「丟到背景執行」，curl 只收到 `?side=sell`，回應 400，說 `code` 和 `price` 是必填的。整個網址用引號包起來。

### 英文的錯誤訊息

`Query<T>` 自動產生的 400 錯誤訊息是英文的（`The side field is required.`）。我們用 `invalid!` 寫的訊息才是中文。第 16 天會學到怎麼把驗證規則的訊息也改成中文。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |

記得先在 `day10` 準備好 `.env` 和金鑰（第 9 天的步驟）。

### 題 1：手續費 API

寫 `charges`。參考解答的回應：

| 網址 `/api/charges?...` | 狀態 | 回應 |
| --- | --- | --- |
| `side=sell&code=2301&price=985&quantity=1000` | 200 | `{"kind":"common","charges":{"amount":985000,"fee":1403,"tax":2955},"total":980642}` |
| `side=buy&code=0099&price=62.7&quantity=500` | 200 | `{"kind":"etf","charges":{"amount":31350,"fee":44,"tax":0},"total":31394}` |
| `side=buy&code=9105&price=1.5&quantity=1000` | 404 | `{"message":"Not Found"}` |

參數不對的時候（這是 Laravel 自動回應的）：

```text
?side=hold&code=2301&price=abc&quantity=0
HTTP/1.1 400 Bad Request
{"message":"The quantity field must be at least 1. (and 2 more errors)","errors":{"quantity":["The quantity field must be at least 1."],"side":["The selected side is invalid."],"price":["The price field is invalid."]}}
```

### 題 2：不合規則的委託

寫 `check`。參考解答的回應：

| 網址 `/api/charges?...` | 狀態 | 回應 |
| --- | --- | --- |
| `side=buy&code=2301&price=985.5&quantity=1500` | 422 | `{"message":"這個價位的價格要是 1 元的倍數。","errors":{"price":["這個價位的價格要是 1 元的倍數。"]}}` |
| `side=buy&code=2301&price=985&quantity=1500` | 422 | `{"message":"超過 1,000 股時要是 1,000 的倍數，零股請另外下單。","errors":{"quantity":[...]}}` |
| `side=buy&code=2301&price=-5&quantity=1000` | 422 | `{"message":"價格要大於 0。","errors":{"price":["價格要大於 0。"]}}` |
| `side=buy&code=0099&price=62.75&quantity=2000` | 200 | `{"kind":"etf","charges":{"amount":125500,"fee":178,"tax":0},"total":125678}` |

62.75 對普通股不行（50～100 元要 0.1 的倍數），對 ETF 可以（50 元以上 0.05）。

## 小結

- `#[laravel::query]` + `Query<T>` 把查詢參數讀成 struct；格式不對 Laravel 自動回應 400。
- `Json(...)` 回傳 JSON；`routing.api` 的路由前面有 `/api`。
- 404 是「沒有這個東西」，422 是「看得懂但不合規則」；`invalid!(欄位 => 訊息)` 回傳欄位錯誤。

## 延伸閱讀

- Laravel for Rust 文件：`docs/requests.md`（Query string input）、`docs/responses.md`（JSON）、`docs/validation.md`（Adding errors after validation）、`docs/errors.md`（HTTP errors）
- [MDN：HTTP 狀態碼](https://developer.mozilla.org/zh-TW/docs/Web/HTTP/Status)
