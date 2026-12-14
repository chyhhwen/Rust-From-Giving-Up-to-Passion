# Day 11｜網頁：模板、版面和過濾器

[← Day 10](../day10/README.md)｜[課程總覽](../README.md)｜[Day 12 →](../day12/README.md)

> 第二週：把規則搬進 Laravel　·　預計 1 小時

## 今天的目標

- 用 MiniJinja 模板回傳 HTML 網頁，用 `data!` 把資料交給模板。
- 用版面（`extends`、`block`）讓每一頁共用同一個外框。
- 寫一個自己的過濾器，像 `{{ cash|twd }}` 那樣在模板裡格式化資料。

## 生活小故事：喜帖

小美要結婚了，請印刷行做喜帖。印刷行有一個固定的版型：外框的花紋、最上面的「囍」字、最下面的地圖，每一張都一樣。中間留了幾格空白：新郎、新娘、日期、餐廳。

小美只要給印刷行一張「資料單」，印刷行就把資料填進空格。日期那格，她說「請印成民國年」，印刷行就照這個格式印出「民國一一五年十二月十四日」。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 固定的版型 | `resources/views/layouts/app.html` |
| 中間留的空格 | `{% block content %}{% endblock %}` |
| 一款喜帖 | `resources/views/charges.html`（`{% extends "layouts.app" %}`） |
| 資料單 | `data! { query, charges, total }` |
| 「印成民國年」 | 過濾器：`{{ today|minguo }}` |

## 原理

### 1. `view` 和 `data!`

```rust
async fn show() -> View {
    view("welcome", data! { starting_cash => market::STARTING_CASH })
}
```

`view("welcome", ...)` 會找 `resources/views/welcome.html`。名字裡的 `.` 代表資料夾，`"layouts.app"` 是 `resources/views/layouts/app.html`。路徑是從**目前所在的資料夾**算的，所以一樣要在 `day11` 裡執行。

`data!` 建立交給模板的資料：

```rust
data! { query, charges, total }                 // 變數名字就是模板裡的名字
data! { query, message => "這個代號不在我們交易的範圍。" }  // 名字 => 值
```

注意是 `=>`，不是 `:`。值只要能 `Serialize` 就行：`Charges` 在模板裡可以寫 `charges.fee`，`Option` 的 `None` 在模板裡是空的。不需要任何資料時寫 `view("welcome", ())`。

### 2. MiniJinja 模板

Laravel for Rust 的模板引擎是 MiniJinja，語法跟 Python 的 Jinja2、Laravel 的 Blade 很像：

| 寫法 | 意思 |
| --- | --- |
| `{{ charges.fee }}` | 印出值（會自動跳脫 HTML，不怕使用者輸入 `<script>`） |
| `{% if charges %}...{% endif %}` | 條件 |
| `{% for date in dates %}...{% endfor %}` | 迴圈 |
| `{{ query.price or "" }}` | 沒有值時印空字串 |
| `{# 註解 #}` | 註解，不會出現在網頁裡 |
| `{{ route("welcome::show") }}` | 某個 handler 的網址 |

### 3. 版面：`extends` 和 `block`

`layouts/app.html` 是外框，留了兩個空格：

```html
<title>{% block title %}{% endblock %} - 迷你交易系統</title>
...
{% block content %}{% endblock %}
```

每一頁說「我用這個外框」，然後填空格：

```html
{% extends "layouts.app" %}

{% block title %}手續費試算{% endblock %}

{% block content %}
    <h1>手續費試算</h1>
    ...
{% endblock %}
```

外框裡的 CSS 寫在 `<style>` 裡，做得很簡單，重點是 Rust。最後一段 `@media (max-width: 600px)` 讓手機上隱藏比較不重要的欄位（第 15 天的股票列表會用到）。

### 4. 過濾器

`{{ starting_cash|twd }}` 會把 `1000000` 印成 `1,000,000`。`twd` 是我們在 `src/app.rs` 登記的，用的就是第 1 天寫的 `format_twd`：

```rust
.with_views(|views, _| {
    views.minijinja(|environment| {
        environment.add_filter("twd", market::format_twd);
    });
})
```

過濾器就是一個普通的 Rust 函式。參數的型別要是模板裡的值能轉過去的：數字用 `i64`，文字用 `String`。日期交給模板時已經變成文字（`"2026-12-14"`），所以題 2 的 `minguo` 收 `String`，再自己 `parse::<Date>()`。

`with_views` 跟 `with_routing` 一樣可以呼叫好幾次，登記的過濾器會疊加。

### 5. GET 表單

題 1 的表單是 `method="GET"`，送出時瀏覽器把欄位變成網址的查詢參數：`/charges?side=sell&code=2301&price=985&quantity=1000`。所以 handler 跟昨天一樣用 `Query<T>`。差別是剛打開頁面時什麼都沒有，所以欄位都是 `Option` 或 `#[default]`：

```rust
#[laravel::query]
#[derive(Serialize)]
struct ChargesQuery {
    side: Option<Side>,
    #[default]
    code: String,
    price: Option<Decimal>,
    quantity: Option<i64>,
}
```

加上 `Serialize`，是為了把 `query` 整個交給模板，讓表單記得剛剛填的值。

只是「查詢」、不會改變任何東西的表單用 GET；會改變資料的（註冊、下單）用 POST，第 16 天會學。

## 對照 trade-system

trade-system 的畫面是用 React 寫的（透過 Inertia），所以它的 `resources/views/` 只有一個 `app.html`，handler 回傳的是 `inertia::render("stocks/Index", props! { ... })`，不是 `view(...)`。格式化金額也是在前端用 JavaScript 做（`resources/js/format.ts`）：

```ts
const whole = new Intl.NumberFormat('zh-TW', { maximumFractionDigits: 0 });

export function formatWhole(value: number) {
    return whole.format(value);
}
```

`props!` 和 `data!` 的寫法一樣，交資料的方式一樣，只是收資料的是 React 元件。迷你交易系統用 MiniJinja 模板，不用學 React 和 Node.js 就能做出完整的網站；第 30 天會比較兩種做法。

## 常見錯誤

### `data!` 裡用了冒號

```rust
view("charges", data! { total: total })
```

```text
error: recursion limit reached while expanding `$crate::__view_data!`
 --> src/main.rs:6:21
  |
6 |     view("charges", data! { total: total })
  |                     ^^^^^^^^^^^^^^^^^^^^^^
  |
  = help: consider increasing the recursion limit by adding a `#![recursion_limit = "256"]` attribute to your crate (`q1`)
```

錯誤訊息完全看不出原因，而且它的建議（加大 recursion limit）沒有用。`data!` 用 `=>`：`data! { total => total }`，或直接 `data! { total }`。

### 模板名字打錯

`view("charge", ...)` 會編譯，打開頁面才得到 500，終端機印出：

```text
ERROR request{... path=/charges route="/charges"}: laravel::errors: the view `charge` doesn't exist: there's no ./resources/views/charge.html
```

`./resources/views` 是從目前所在的資料夾算的。名字沒錯卻找不到，就檢查是不是在 `day11` 裡執行。

### 過濾器沒有登記

題 2 還沒寫完時打開 `/dates`，會得到 500：

```text
ERROR request{... path=/dates route="/dates"}: laravel::errors: unknown filter: filter minguo is unknown (./resources/views/dates.html:8)
```

錯誤會指出是模板的第幾行。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |

模板都已經寫好了（`resources/views/charges.html`、`dates.html`），打開看看它們用了哪些資料。

### 題 1：手續費試算頁

寫 `show`，打開 <http://127.0.0.1:8000/charges>。參考解答填「賣出、2301、985、1000」送出後，網址變成 `/charges?side=sell&code=2301&price=985&quantity=1000`，表單記得剛剛填的值，下面多一張表：

| | |
| --- | --- |
| 成交金額 | 985,000 |
| 手續費 | 1,403 |
| 證交稅 | 2,955 |
| 實際拿到 | **980,642** |

代號填 9105，會看到紅字「這個代號不在我們交易的範圍。」

首頁 <http://127.0.0.1:8000/> 也從文字變成網頁了，最後一行是「每個新帳號有 1,000,000 元。」

### 題 2：自己的過濾器

寫 `minguo`，並在 `main` 裡登記。打開 <http://127.0.0.1:8000/dates>，參考解答顯示：

```text
台北今天是 2026-12-14，也就是民國 115/12/14。

西元         民國        證交所檔案裡寫
2026-12-01  115/12/01  1151201
2026-12-02  115/12/02  1151202
2026-12-03  115/12/03  1151203
2026-12-04  115/12/04  1151204
2026-12-07  115/12/07  1151207

每個新帳號有 1,000,000 元。
```

最後一欄是 `{{ date|minguo|replace("/", "") }}`：過濾器可以串起來用，`replace` 是 MiniJinja 內建的。

## 小結

- `view("名字", data! { ... })` 用 `resources/views/名字.html` 產生網頁；`data!` 用 `=>`。
- `{% extends %}` 和 `{% block %}` 讓每一頁共用版面。
- 過濾器是普通的 Rust 函式，用 `add_filter` 登記；`twd` 就是第 1 天的 `format_twd`。
- 查詢用 GET 表單 + `Query<T>`，欄位用 `Option` 或 `#[default]`。

## 延伸閱讀

- Laravel for Rust 文件：`docs/views.md`、`docs/templates.md`
- [MiniJinja 的模板語法（英文）](https://docs.rs/minijinja/latest/minijinja/syntax/index.html)
