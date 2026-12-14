# Day 16｜表單：CSRF、驗證和中文錯誤訊息

[← Day 15](../day15/README.md)｜[課程總覽](../README.md)｜[Day 17 →](../day17/README.md)

> 第三週：會員和下單　·　預計 1 小時

## 今天的目標

- 在股票頁做一個「試算」表單，用 POST 送出。
- 知道 CSRF token 是什麼、為什麼每個 POST 表單都要有。
- 用 `#[laravel::input]` 和 `Valid<T>` 驗證表單，錯誤訊息用中文，顯示在欄位旁邊，打過的字留著。

## 生活小故事：銀行的填單櫃台

小美去銀行匯款。櫃台給她一張單子，上面印著流水號。她填好交回去，行員先看流水號是不是銀行自己發出去的單子（不是外面撿來的），再一格一格檢查：金額有沒有填、是不是數字、帳號長度對不對。

有一格錯了，行員不會把整張單子丟掉，而是用紅筆圈起來、在旁邊寫「金額請填數字」，把單子還給小美，其他格她填的字都還在。全部都對了，行員才拿去算手續費，把明細交給她看。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 單子上的流水號 | `{{ csrf_field() }}` |
| 外面撿來的單子 | 沒有 token 的 POST → 419 |
| 一格一格檢查 | `#[validate(...)]` |
| 紅筆寫的「金額請填數字」 | `.message("...")`、`error("price")` |
| 其他格的字都還在 | `old("price", ...)` |
| 只看單子本身看不出來的錯 | `invalid!(price => ...)` |
| 手續費明細 | `Redirect::back().with("preview", ...)` |

## 原理

### 1. 開始之前

今天的 `src/` 有了昨天的股票列表和股票頁（`src/http/handlers/stocks.rs`），選單也多了「股票」。一樣先準備 `.env` 和金鑰。股價用的是同一個 `passion` 資料庫，昨天匯入過就不用再匯入。

### 2. POST 表單和 CSRF

`resources/views/stocks/show.html` 的試算表單：

```html
<form method="POST" action="{{ route("order_previews::store") }}">
    {{ csrf_field() }}
    <input type="hidden" name="stock_id" value="{{ stock.id }}">
    ...
</form>
```

`csrf_field()` 會變成一個隱藏欄位 `_token`，值是只有你這個 session 知道的一串字。如果有壞人做了一個網頁，偷偷用你的瀏覽器 POST 到我們的網站（你的 cookie 會跟著送出去），他拿不到這串字，Laravel 就回 `419 Page Expired`。這叫跨站請求偽造（Cross-Site Request Forgery）。

`web` 群組的路由會自動檢查，不用自己寫。

### 3. 描述表單：`#[laravel::input]`

```rust
#[laravel::input]
#[validate(anyone)]
#[derive(Serialize)]
pub struct NewOrder {
    #[validate(required, exists(Stock::id))]
    stock_id: i64,
    #[validate(required.message("請選擇買進或賣出。"), invalid = "請選擇買進或賣出。")]
    side: Side,
    #[validate(
        required.message("請輸入價格。"),
        min_value(0.01).message("價格要大於 0。"),
        max_value(9_999.95).message("價格太高了。"),
        decimal(0, 2).message("價格最多兩位小數。"),
        invalid = "價格要是數字。",
    )]
    price: Decimal,
    ...
}
```

- 每個欄位的規則寫在 `#[validate(...)]` 裡，用逗號隔開。`.message("...")` 換掉那條規則預設的英文訊息。
- `invalid = "..."` 是「根本讀不成這個型別」時的訊息：`side=hold` 不是 `Side`、`quantity=abc` 不是 `i64`。
- `exists(Stock::id)` 檢查 `stocks` 表裡真的有這個 id。
- `#[validate(anyone)]` 說「誰都可以送這個表單」。Laravel 一定要你回答這個問題，不回答就編譯失敗（見常見錯誤）。明天有了會員，就改成 `#[validate(authenticated)]`。

handler 收 `Valid<NewOrder>`：

```rust
pub async fn store(Valid(form): Valid<NewOrder>) -> laravel::Result<Redirect> {
```

只有全部規則都過了，handler 才會被呼叫。沒過的話，Laravel 把錯誤和使用者打的字放進 session，轉回上一頁。

### 4. 在模板裡顯示錯誤和舊的值

```html
<label>限價（元） <input name="price" inputmode="decimal" value="{{ old("price", preview.price if preview else "") }}"></label>
{% if error("price") %}<p class="error">{{ error("price") }}</p>{% endif %}
```

- `error("price")`：這個欄位的第一個錯誤訊息。
- `old("price", 預設值)`：上一次送出時打的字；第一次打開頁面沒有，就用預設值。

### 5. 欄位規則做不到的檢查：`invalid!`

「985.5 元」本身是個合法的價格，但小島半導體在 985 元這個價位一格是 1 元，所以不行。這要看是哪支股票，單一欄位的規則做不到，所以在 handler 裡找到股票以後再檢查：

```rust
if !(&self.price / &tick).is_integer() {
    invalid!(price => format!("這個價位的價格要是 {tick} 元的倍數。"));
}
```

第 10 天在 API 裡用過 `invalid!`，那時候回 422 JSON。現在是網頁表單，同一行程式會轉回上一頁，錯誤顯示在價格旁邊。

### 6. 把結果帶回上一頁

```rust
Ok(Redirect::back().with("preview", preview))
```

`with` 把資料放進 session，只留到下一個請求。股票頁用 `session("preview")` 拿出來顯示，重新整理一次就不見了。這叫「快閃資料」（flash data）。

先 POST、再轉址、最後 GET（Post/Redirect/Get），使用者按重新整理時，瀏覽器不會問「要重新送出表單嗎」，也不會重送一次。

## 對照 trade-system

trade-system 的 `src/http/handlers/orders.rs` 的 `NewOrder` 跟題 1 幾乎一樣：

```rust
#[laravel::input(fills = Order)]
#[validate(authenticated)]
#[derive(Clone, Serialize)]
pub struct NewOrder {
    #[validate(required, exists(Stock::id))]
    stock_id: i64,
    #[validate(required.message("請選擇買進或賣出。"), invalid = "請選擇買進或賣出。")]
    side: Side,
    #[validate(
        required.message("請輸入價格。"),
        min_value(0.01).message("價格要大於 0。"),
        max_value(999_999.99).message("價格太高了。"),
        decimal(0, 2).message("價格最多兩位小數。"),
        invalid = "價格要是數字。",
    )]
    price: Decimal,
```

三個不一樣的地方：

- `fills = Order`：表單可以直接變成一筆 `Order`，第 18 天會用到。
- `authenticated`：要登入才能送，明天會改。
- 價格上限是 999,999.99，因為它也做美股。我們只做台股，台股的價格到不了一萬元，所以用 9,999.95。

## 常見錯誤

### 沒說誰可以送

```text
error[E0277]: `NewOrder` doesn't say who may submit it
    --> src/main.rs:52:37
     |
  52 |     pub async fn store(Valid(form): Valid<NewOrder>) -> laravel::Result<Redirect> {
     |                                     ^^^^^^^^^^^^^^^ `NewOrder` doesn't implement `ValidatesRequest`
     |
     = note: implement `ValidatesRequest` for `NewOrder` with `async fn authorize(request: &Request) -> laravel::Result<bool>`, or add `#[validate(authorize(PostPolicy::update))]` to check a policy, or `#[validate(authenticated)]` to let any logged-in user submit it, or `#[validate(anyone)]` to let anyone submit it
```

`note` 列出了所有選項。今天選 `#[validate(anyone)]`。

### `.message` 寫錯位置

```text
error[E0425]: cannot find function `message` in this scope
 --> src/main.rs:5:43
  |
5 |     #[validate(required, min_value(0.01), message("價格要大於 0。"))]
  |                                           ^^^^^^^ not found in this scope
```

訊息要接在規則後面：`min_value(0.01).message("價格要大於 0。")`。

### 419 Page Expired

```text
POST    419  /order-previews  2.4ms
```

表單裡少了 `{{ csrf_field() }}`，或是 session 過期了。用 `curl` 直接 POST 也會這樣，因為沒有 token。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1`，打開 <http://127.0.0.1:8000/stocks/2301> | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2`，打開 <http://127.0.0.1:8000/stocks/2301> | `cargo run --example q2` |

### 題 1：試算表單

替 `NewOrder` 加上規則，寫 `store`。參考解答，在 2301 的頁面上：

| 填的 | 結果 |
| --- | --- |
| 買進、985、1000 | 成交金額 985,000 元、手續費 1,403 元、要付 986,403 元 |
| 賣出、985、1000 | 證交稅 2,955 元、可以拿回 980,642 元 |
| 價格 -1、股數 abc | 「價格要大於 0。」「股數要是整數。」 |
| 價格和股數都空白 | 「價格要是數字。」「請輸入股數。」 |
| 價格 985.123、股數 500000 | 「價格最多兩位小數。」「一筆最多 499,000 股。」 |

錯的時候，欄位裡還是你剛剛打的字。空白的價格是「價格要是數字。」而不是「請輸入價格。」：瀏覽器送來的是空字串，讀不成 `Decimal`，先被 `invalid` 擋下來。

### 題 2：證交所的規則

加上 `check`。參考解答：

| 股票 | 填的 | 結果 |
| --- | --- | --- |
| 2301 | 買進、985.5、1000 | 「這個價位的價格要是 1 元的倍數。」 |
| 2301 | 買進、985、1500 | 「超過 1,000 股時要是 1,000 的倍數，零股請另外下單。」 |
| 2301 | 買進、985、500 | 零股可以，要付 493,201 元（成交金額 492,500 元、手續費 701 元） |
| 2881 | 買進、88.85、2000 | 「這個價位的價格要是 0.1 元的倍數。」 |
| 2881 | 買進、88.9、2000 | 要付 178,053 元 |

## 小結

- POST 表單要有 `{{ csrf_field() }}`，沒有 token 的請求回 419。
- `#[laravel::input]` 加上 `#[validate(...)]` 描述表單，`.message` 換成中文；handler 收 `Valid<T>`，沒過就自動轉回去。
- 模板用 `error("欄位")` 顯示錯誤、`old("欄位", 預設值)` 保留打過的字。
- 看得到別的資料才能判斷的錯，在 handler 裡用 `invalid!`。
- 成功時 `Redirect::back().with(...)`，用快閃資料把結果帶回去。

## 延伸閱讀

- Laravel for Rust 文件：`docs/validation.md`、`docs/csrf.md`、`docs/session.md`（flash data）、`docs/templates.md`（validation errors and old input）
