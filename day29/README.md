# Day 29｜專案日：漲跌停，和完整的迷你交易系統

[← Day 28](../day28/README.md)｜[課程總覽](../README.md)｜[Day 30 →](../day30/README.md)

> 結業：完整的迷你交易系統　·　預計 1.5 小時

## 今天的目標

- 寫出台股的漲跌停：前一天收盤價的上下 10%，再對齊到升降單位。
- 這次不在 `src/bin/` 練習，而是**直接改 `src/`**：把漲跌停加進下單的檢查，讓 `tests/limits.rs` 全部通過。
- 打開 `solution/`，從註冊、下單、匯入股價到資產頁，把整個迷你交易系統走一遍。

## 生活小故事：一天最多漲一成

小美的早餐店旁邊有個市場，管理委員會訂了一條規則：每個攤位的價格，一天最多比昨天貴一成、便宜一成。

- 蛋餅昨天 49.7 元，今天最多 54.67 元。可是店裡的價目表一格是 1 角，54.67 元寫不上去，只能寫 54.6 元。**往下**對齊，才不會超過一成。
- 跌價也一樣：最多便宜到 44.73 元，價目表一格是 5 分，寫 44.75 元。**往上**對齊，才不會跌超過一成。
- 客人拿單子來，阿傑先看價格有沒有超過範圍，超過就退回去，連單子都不收。

| 故事裡 | 迷你交易系統裡 |
| --- | --- |
| 昨天的價格 | 交易日前一天的收盤價 `previous_close` |
| 最多貴一成，往下對齊 | `StockKind::limit_up` |
| 最多便宜一成，往上對齊 | `StockKind::limit_down` |
| 價目表一格多少 | 第 2 天的升降單位 `tick` |
| 超過範圍連單子都不收 | `NewOrder::check` 裡的 `invalid!(price => ...)` |

## 原理

### 1. 今天 `src/` 的變動

`src/` 跟第 28 天差不多：`src/models/stock.rs` 的 `StockKind` 多了 `limit_up`、`limit_down` 兩個空殼（裡面是 `todo!()`），等你在題 2 寫完。第 28 天的兩個參考解答搬進了 `tests/`：

- `tests/time.rs`：撥時鐘的測試。
- `tests/import.rs`：假的證交所。

今天多了兩樣東西：

- `tests/limits.rs`：漲跌停的測試，**已經寫好了**。現在跑它，6 個只會過 1 個。題 2 就是讓它全部通過。
- `solution/`：做完今天的完整迷你交易系統，也是題 2 的參考解答。

### 2. 漲跌停怎麼算

第 5 天說過，台股一天最多漲跌 10%；第 14 天看到鎖漲停的 2603 只漲了 9.86%。規則是：

- **漲停價**：前一天收盤價 × 1.1，往**下**對齊到那個價位的升降單位。
- **跌停價**：前一天收盤價 × 0.9，往**上**對齊；剛好在格子上就不動。

「那個價位」指的是乘出來的價格，不是前一天的收盤價。用練習資料算幾個：

| 股票 | 前一天收盤 | × 1.1 | 一格 | 漲停 | × 0.9 | 一格 | 跌停 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 2603 藍鯨航運 | 49.70 | 54.67 | 0.10 | 54.60 | 44.73 | 0.05 | 44.75 |
| 6201 小確幸生技 | 8.83 | 9.713 | 0.01 | 9.71 | 7.947 | 0.01 | 7.95 |
| 2301 小島半導體 | 989.00 | 1087.9 | 5 | 1085.00 | 890.1 | 1 | 891.00 |
| 0099 練習台灣五十（ETF） | 62.80 | 69.08 | 0.05 | 69.05 | 56.52 | 0.05 | 56.55 |

2603 在 12-02 整天都是 54.60，6201 整天都是 7.95：第 14 天說的鎖漲停和鎖跌停，價格就停在這兩個數字。我用同樣的規則把五個練習檔裡每支股票的每一天都算過一次，沒有一天的最高或最低超出範圍。

「對齊」用 Decimal 寫：

```rust
let raw = close * Decimal::from(11) / Decimal::from(10);
let tick = self.tick(&raw);
// 正數的 to_i64 會把小數捨去，就是往下對齊。
let steps = (&raw / &tick).to_i64().expect("價格放得進 i64");

(tick * Decimal::from(steps)).with_scale(2)
```

`54.67 / 0.10 = 546.7`，捨去變成 546 格，`546 × 0.10 = 54.60`。跌停那邊，`44.73 / 0.05 = 894.6` 不是整數，往上一格變 895，`895 × 0.05 = 44.75`。

這門課的版本只照「上下 10%，再對齊」這一條。證交所還有其他特別的情況，想做得更完整，要去看證交所網站的交易制度說明。

### 3. 「前一天」是哪一天

委託在**交易日**撮合，所以要看交易日前一天的收盤價。`solution/` 在 `Stock` 加了一個方法：

```rust
/// `date` 以前最近一天的收盤價，算漲跌停用；還沒有股價時是 `None`。（第 29 天）
pub async fn previous_close(&self, date: Date) -> laravel::Result<Option<Decimal>> {
    DailyPrice::query()
        .filter(DailyPrice::stock_id.eq(self.id))
        .filter(DailyPrice::date.lt(date))
        .order_by(DailyPrice::date.desc())
        .value(DailyPrice::close)
        .await
}
```

- 12-02 早上 8 點下單：交易日是 12-02，看 12-01 的收盤。
- 12-02 晚上 8 點下單：交易日是 12-03，看 12-02 的收盤。
- 用「`date` 以前最近一天」而不是「`date` 減一天」，週一的單就會看到週五的收盤。

有兩個情況這個版本處理不好，先記下來：

- 9 點開盤以後、下午匯入當天股價以前下的單，交易日是明天，可是今天的收盤價還沒進資料庫，用到的是昨天的。
- 還沒有股價的股票不知道前一天收多少，就**不檢查**。

### 4. 把檢查放進 `NewOrder::check`

`NewOrder::check` 從第 16 天開始檢查升降單位和零股，第 18 天加上現金和股數。漲跌停加在升降單位後面：

```rust
// 第 29 天：價格不能超過漲跌停。還沒有股價的股票不知道前一天收多少，就不檢查。
if let Some(close) = stock.previous_close(Order::next_trade_date()?).await? {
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

試算（`/order-previews`）和送出（`/orders`）都呼叫 `check`，所以兩邊一起擋。錯誤訊息跟其他驗證一樣，回到表單、顯示在價格欄位下面。

### 5. 完整的迷你交易系統：`solution/`

`solution/` 是今天做完的樣子，多一個 `src/main.rs`，所以不用 `--bin` 或 `--example`：

```text
cd solution
cp ../.env .env
cargo run -- migrate
cargo run -- serve
```

用同一個 `passion` 資料庫，打開 <http://127.0.0.1:8000> 走一遍第 1 天說的流程：

1. 註冊，資產頁是 1,000,000 元現金。
2. 到股票頁找 2603，限價填比漲停高一點的價格，按試算，看到「漲停價是 … 元，價格不能更高。」
3. 改成範圍內的價格送出，委託列表多一筆「等待中」，資產頁的委託保留多了這筆錢。
4. 用第 22 天的方法把練習股價匯入成交易日那天：`cargo run -- prices:import --file ../data/practice-3.csv --date 交易日`。
5. 委託變成成交或失效，資產頁的持股和損益跟著變。

`cargo test` 一次跑完 `tests/` 的 19 個測試：

```text
running 4 tests
....
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.53s

running 3 tests
...
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s

running 6 tests
......
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s

running 2 tests
..
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

running 4 tests
....
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
```

順序是 `http`、`import`、`limits`、`settlement`、`time`。

## 對照 trade-system

trade-system 下單時**沒有**檢查漲跌停。它只在看股價時認得「鎖漲停、鎖跌停」，`src/models/daily_price.rs`：

```rust
impl DailyPrice {
    /// The stock rose to one price and stayed there, as when it's locked at its upper limit with no sellers.
    pub fn is_locked_up(&self) -> bool {
        self.high == self.low && self.change > Decimal::from(0)
    }

    /// The stock fell to one price and stayed there, as when it's locked at its lower limit with no buyers.
    pub fn is_locked_down(&self) -> bool {
        self.high == self.low && self.change < Decimal::from(0)
    }
}
```

所以今天這個功能，是迷你交易系統有、trade-system 還沒有的。第 30 天就把它加進 trade-system。要多想一件事：trade-system 也交易美股，美股沒有漲跌停（第 5 天的 `fill_price` 多一個 `market` 參數，也是這個原因）。

## 常見錯誤

### 乘 1.1

```rust
close * 1.1
```

```text
error[E0277]: cannot multiply `&laravel::numeric::Decimal` by `{float}`
   --> src/main.rs:3:11
    |
  3 |     close * 1.1
    |           ^ no implementation for `&laravel::numeric::Decimal * {float}`
```

`1.1` 是 `f64`，第 1 天說過它存不準。寫成 `close * Decimal::from(11) / Decimal::from(10)`。

### 用收盤價的升降單位

寫成 `kind.tick(close)`，看的是 49.70 那一格（0.05），不是 54.67 那一格（0.10）：

```text
2603 藍鯨航運 2026-12-01 收 49.70
下一個交易日：漲停 54.65、跌停 44.75
2026-12-02 最高 54.60、最低 54.60：在範圍內
```

54.65 在 50 元以上根本掛不出去（要是 0.10 的倍數），12-02 也就沒被認成鎖漲停。

### 忘了 `with_scale(2)`

```text
assertion `left == right` failed: 49.70 的漲停
  left: "54.6"
 right: "54.60"
```

數字一樣大，印出來不一樣。錯誤訊息裡的「漲停價是 54.6 元」也會跟測試對不上。

### 還沒把方法搬進 `src/`

一開始跑 `cargo test --test limits`：

```text
thread 'limits_are_ten_percent_rounded_into_the_ticks' (25834) panicked at day29/src/models/stock.rs:53:9:
not yet implemented: 把題 1 的 limit_up 搬過來
...
test result: FAILED. 1 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.53s
```

這是預期的：題 2 的第一步，就是把題 1 的兩個函式搬進 `src/models/stock.rs` 的空殼。唯一會過的是「沒有股價就不檢查」那個，因為現在本來就什麼都不檢查。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1 -- prices:limits 2603 --date 2026-12-01` | `cargo run --example q1 -- prices:limits 2603 --date 2026-12-01` |
| 題 2 | 改 `src/`，跑 `cargo test --test limits` | `solution/`：`cd solution && cargo test --test limits` |

### 題 1：漲停價和跌停價

`src/bin/q1.rs` 的指令已經寫好，完成 `limit_up` 和 `limit_down`。它會用某天的收盤價算出漲跌停，再拿下一天的股價對答案：

```text
$ cargo run --example q1 -- prices:limits 2603 --date 2026-12-01
2603 藍鯨航運 2026-12-01 收 49.70
下一個交易日：漲停 54.60、跌停 44.75
2026-12-02 最高 54.60、最低 54.60：鎖漲停
$ cargo run --example q1 -- prices:limits 6201 --date 2026-12-01
6201 小確幸生技 2026-12-01 收 8.83
下一個交易日：漲停 9.71、跌停 7.95
2026-12-02 最高 7.95、最低 7.95：鎖跌停
$ cargo run --example q1 -- prices:limits 2301 --date 2026-12-01
2301 小島半導體 2026-12-01 收 989.00
下一個交易日：漲停 1085.00、跌停 891.00
2026-12-02 最高 1005.00、最低 989.00：在範圍內
$ cargo run --example q1 -- prices:limits 0099 --date 2026-12-03
0099 練習台灣五十 2026-12-03 收 62.80
下一個交易日：漲停 69.05、跌停 56.55
2026-12-04 最高 62.80、最低 62.15：在範圍內
$ cargo run --example q1 -- prices:limits 9999
找不到 9999
```

不加 `--date` 就用資料庫裡最新的收盤價。你在第 22～24 天把練習檔匯入成哪幾天，最新的就是哪天，所以結果每個人不一樣。

### 題 2：下單時擋下漲跌停以外的價格

1. 把題 1 的兩個函式搬進 `src/models/stock.rs` 的 `StockKind::limit_up`、`StockKind::limit_down`，換掉 `todo!()`；`kind.tick(...)` 要改成 `self.tick(...)`。
2. 在 `Stock` 加 `previous_close(&self, date: Date)`：`date` 以前最近一天的收盤價。
3. 在 `src/http/handlers/orders.rs` 的 `NewOrder::check` 裡，價格比漲停高、比跌停低就 `invalid!`，訊息照 `tests/limits.rs` 寫的。
4. 跑 `cargo test --test limits`，6 個都要過：

```text
running 6 tests
......
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
```

再跑一次 `cargo test`，確定前幾天的測試沒有被你改壞。

## 小結

- 漲停：前一天收盤 × 1.1 往下對齊；跌停：× 0.9 往上對齊。對齊用的是**乘出來那個價位**的升降單位。
- 「前一天」是交易日以前最近一天有股價的日子；還沒有股價就不檢查。
- 規則寫在 model（`StockKind`），檢查寫在 `NewOrder::check`，試算和送出一起擋。
- 先有測試再改程式：`tests/limits.rs` 從編譯失敗到全部通過，就是做完了。
- `solution/` 是完整的迷你交易系統：`cargo run -- serve` 開網站，`cargo test` 跑全部測試。

## 延伸閱讀

- 臺灣證券交易所網站的「交易制度」說明：升降單位、漲跌幅
- Laravel for Rust 文件：`docs/validation.md`（Adding errors after validation）、`docs/testing.md`（Validation assertions）
