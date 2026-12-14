# Day 30｜替 trade-system 加一個功能，和接下來

[← Day 29](../day29/README.md)｜[課程總覽](../README.md)

> 結業：完整的迷你交易系統　·　預計 1.5 小時

## 今天的目標

- 把第 29 天的漲跌停，加進**真正的** trade-system：照它的寫法、跑它的測試。
- 比較兩種畫面的做法：我們用的 MiniJinja 模板，和 trade-system 用的 Inertia + React（第 11、15 天說過今天會比較）。
- 看看迷你交易系統還少了什麼，接下來可以往哪裡走：富果即時行情、美股、React 前端。

## 生活小故事：到別人的店幫忙

小美的早餐店開得很順，隔壁阿傑的店請她去幫忙加一道新菜：

- 菜是同一道（漲跌停），可是阿傑的廚房比較大：同時做中式和西式（台股和美股），西式那邊沒有「一天最多漲一成」的規矩。
- 阿傑的店有自己的習慣：菜單用英文寫註解，出菜前一定要過他的檢查表（`cargo fmt`、`cargo clippy`、`cargo test`）。
- 小美不直接改阿傑的菜單，而是寫好一張「改這幾行」的單子（修補檔），讓阿傑自己決定要不要用。

| 故事裡 | 今天 |
| --- | --- |
| 阿傑的店 | trade-system |
| 中式、西式 | `Market::Tw`、`Market::Us` |
| 店裡的習慣 | trade-system 的 `AGENTS.md`：英文註解、測試寫法 |
| 出菜前的檢查表 | `cargo fmt --check`、`cargo clippy --all-targets`、`cargo test` |
| 「改這幾行」的單子 | `trade-system-patch/daily-limits.patch` |

## 原理

### 1. 迷你交易系統和 trade-system 差在哪

| | 迷你交易系統（`day29/solution`） | trade-system（`48258b3`，v7） |
| --- | --- | --- |
| 畫面 | MiniJinja 模板（`resources/views/*.html`） | Inertia + React + TypeScript + Tailwind（`resources/js/pages/*.tsx`） |
| 市場 | 台股 | 台股和美股（`Market::Tw`、`Market::Us`） |
| 撮合 | 收盤後用當天的開高低收 | 加上富果即時行情：盤中照即時價格撮合，零股每分鐘撮合一次 |
| 股價 | 證交所的收盤檔 | 證交所的收盤檔、富果的歷史和盤中資料、美股用 Massive |
| 股票頁 | 最近幾天的股價表格 | 加上 K 線圖（v6） |
| 漲跌停 | 下單時檢查（第 29 天） | 只認得鎖漲停、鎖跌停，下單時**不**檢查 |
| 測試 | 19 個 | 90 個（87 個 `#[laravel::test]`、3 個 `#[test]`） |

這門課做的是左邊那欄：沒有金鑰、不用 Node.js 也做得出來的部分。右邊多出來的，第 4 節會說怎麼接下去。

### 2. 替 trade-system 加漲跌停

邏輯跟第 29 天一樣，要配合 trade-system 改三個地方：

**只管台股。** trade-system 的 `NewOrder::check` 已經用 `stock.market == Market::Tw` 區分零股的規則，漲跌停也照做：

```rust
        // A stock with no prices yet has no close to measure its limits from, so any price goes.
        if stock.market == Market::Tw
            && let Some(close) = stock.previous_close(Order::next_trade_date(Market::Tw)?).await?
        {
            let up = stock.kind.limit_up(&close);
            let down = stock.kind.limit_down(&close);

            if self.price > up {
                invalid!(price => format!("漲停價是 {up} 元，價格不能更高。"));
            }

            if self.price < down {
                invalid!(price => format!("跌停價是 {down} 元，價格不能更低。"));
            }
        }
```

`if ... && let Some(close) = ...` 叫 let chain：條件和 `if let` 寫在同一個 `if` 裡，Rust 2024 版才有。trade-system 的 `next_trade_date` 要傳市場，因為台股和美股開盤時間不同。

**照它的習慣。** trade-system 的 `AGENTS.md` 寫著：註解要少、只寫不明顯的「為什麼」。它的註解是英文，給使用者看的訊息是中文。`limit_up`、`limit_down`、`previous_close` 的寫法跟第 29 天一樣，只是說明換成英文。

**照它的測試寫法。** 要看錯誤訊息的文字，trade-system 的寫法是跟著轉址走到下一頁，再看 Inertia 頁面的 props：

```rust
            app.post(uri)
                .acting_as(&user)
                .from("/stocks")
                .form(form(&stock, "buy", price, "1000"))
                .follow_redirects()
                .await
                .assert_inertia()
                .equals("errors.price", error);
```

修補檔一共加了三個測試：

- `tests/orders.rs` 的 `daily_limits_are_ten_percent_rounded_into_price_steps`：第 29 天那張表。
- `tests/orders.rs` 的 `taiwanese_orders_stay_within_the_daily_limits`：試算和送出都擋，剛好等於漲停、跌停的價格可以送出。
- `tests/us_stocks.rs` 的 `us_orders_have_no_daily_limits`：前一天收 50 美元，下 100.25 美元的單照樣成功。

我在 `48258b3` 上試過：

```text
$ git apply --check daily-limits.patch      （沒有輸出，代表套得上）
$ cargo fmt --check                          （沒有輸出）
$ cargo clippy --all-targets                 （沒有警告）
$ cargo test
套用前：90 個測試通過
套用後：93 個測試通過
```

想確定新的測試真的會抓到錯，我把兩個 `if` 改成 `if false && ...` 再跑 `cargo test --test orders`：

```text
thread 'taiwanese_orders_stay_within_the_daily_limits' (24128) panicked at tests/orders.rs:197:18:
expected the Inertia page to have prop `errors.price`
test result: FAILED. 11 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.87s
```

### 3. 模板和 Inertia + React

第 11、15 天說過，兩種做法查資料的方式一樣，只有最後交給誰畫不同。股票列表的最後一行：

```rust
// 迷你交易系統
Ok(view("stocks.index", data! { stocks, filters, watched }))
```

```rust
// trade-system
Ok(inertia::render("stocks/Index", props! { stocks, filters, watched }))
```

`view` 在伺服器把 HTML 組好送出去；`inertia::render` 送出去的是資料，由瀏覽器裡的 React 元件畫。trade-system 的委託頁 `resources/js/pages/orders/Index.tsx` 開頭：

```tsx
interface Props {
    market: Market;
    orders: Paginated<Order>;
    tradeDate: string;
}

export default function Index({ market, orders, tradeDate }: Props) {
```

| | MiniJinja 模板 | Inertia + React |
| --- | --- | --- |
| 要裝的 | 只有 Rust | 加上 Node.js、npm，`npm run build` 打包前端 |
| 寫在哪 | `resources/views/*.html` | `resources/js/pages/*.tsx`，加上共用的元件 |
| 換頁 | 整頁重新載入 | 只換資料，不用整頁重載 |
| 型別 | 模板拿到什麼欄位，執行時才知道 | TypeScript 的 `Props` 寫出每個欄位的型別 |
| 適合 | 表單、表格為主的網站 | K 線圖、盤中自動更新這種要互動的畫面 |
| 測試 | `assert_view_has`、`assert_see` | `assert_inertia().equals("…", …)` |

迷你交易系統選模板，是為了讓這門課只需要 Rust。真的要做 K 線圖、即時報價，就會像 trade-system 一樣換成 React。

### 4. 接下來可以學什麼

這三個主題都要多裝東西或申請金鑰，所以沒放進 30 天，留給之後的章節：

- **富果即時行情**：trade-system 的 `src/actions/quotes.rs` 從富果的 API 拿盤中報價。要在 `.env` 填 `FUGLE_API_KEY`；沒填就跟迷你交易系統一樣，只做收盤撮合。測試在 `tests/live.rs`，有 19 個，用第 28 天的 `client::fake()` 假裝富果。
- **美股**：`src/actions/us_prices.rs` 從 Massive 拿美股的收盤價，要填 `MASSIVE_API_KEY`。美股的錢用美分記、沒有手續費、沒有漲跌停，開盤時間跟著美東的夏令時間變，台灣看起來是晚上 9 點半或 10 點半。測試在 `tests/us_stocks.rs`，用第 28 天的 `travel_to` 撥到紐約時間。
- **Inertia + React**：`resources/js/pages/` 的 8 個頁面。先讀 `Dashboard.tsx` 和 `orders/Index.tsx`，對照你在第 24、20 天寫的模板，會比較容易看懂。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | 在 trade-system 加漲跌停，跑 `cargo test` | `trade-system-patch/daily-limits.patch` |

### 題 1：替 trade-system 加漲跌停

先確定你的 trade-system 在 `48258b3`，而且原本的測試都會過：

```text
cd trade-system
git log --oneline -1
cargo test
```

開一個新分支，自己照第 29 天的做法改：

1. `src/models/stock.rs`：`StockKind::limit_up`、`StockKind::limit_down`、`Stock::previous_close`。
2. `src/http/handlers/orders.rs`：在 `NewOrder::check` 裡，只對 `Market::Tw` 檢查。
3. 測試：台股的上下限、美股不檢查。錯誤訊息用 `.follow_redirects().assert_inertia().equals("errors.price", …)` 看。
4. `cargo fmt --check`、`cargo clippy --all-targets`、`cargo test` 都過。

卡住了，或想對答案，可以直接套用參考解答：

```text
git apply ../Rust-From-Giving-Up-to-Passion/day30/trade-system-patch/daily-limits.patch
cargo test
```

路徑換成你放課程的資料夾。套用以後，要不要 commit、push、開 PR，由你決定。

## 小結

- 同一個功能放進不同的專案，要配合那個專案：它的市場、它的註解習慣、它的測試寫法。
- 改別人的專案，先跑一次原本的測試，改完再跑一次，數字對得上才算數。
- 模板和 Inertia 查資料的方式一樣，差在畫面交給伺服器還是瀏覽器畫。
- 富果即時行情、美股、React 前端，是接下來的章節。

## 結業

30 天前，你只會寫 Rust 的 struct 和 trait。現在你做出了一個有會員、下單、撮合、排程和測試的網站，也替一個真正的專案加了一個功能。

謝謝你從放棄走到熱愛。

## 延伸閱讀

- trade-system 的 `AGENTS.md`、`tests/orders.rs`、`tests/us_stocks.rs`
- Laravel for Rust 文件：`docs/inertia.md`、`docs/testing.md`（Testing Inertia pages）、`docs/http-client.md`（Faking responses）
