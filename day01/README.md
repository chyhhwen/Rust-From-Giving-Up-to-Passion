# Day 1｜課程地圖：從放棄到熱情

[課程總覽](../README.md)｜[Day 2 →](../day02/README.md)

> 第一週：純 Rust 的交易規則　·　預計 1 小時

## 今天的目標

- 知道這 30 天要做出什麼：一個用虛擬現金買賣台股的「迷你交易系統」。
- 裝好這門課需要的工具：Rust 1.99 以上、MySQL 8。
- 知道為什麼程式裡的錢不能用 `f64`，以及這門課怎麼存錢和股價。

## 生活小故事：小明的模擬股票帳戶

上完「從入門到放棄」，小明把毛球貓的程式碼讀了一遍，覺得自己好像懂了 Rust，又好像什麼都還不會寫。他跟小美抱怨：「我會 struct、會 trait、會 `?`，可是要我從零做一個網站，我連第一行要寫什麼都不知道。」

小美最近在學投資，她說：「那你幫我做一個練習下單的網站好了。給我 100 萬假的錢，我掛單買股票，收盤後告訴我有沒有成交、扣了多少手續費。我不想一開始就拿真的錢去試。」

小明覺得這題目剛剛好：有會員、有表單、有資料庫、有排程、有算錢的規則，每一樣都是真的網站會遇到的東西。阿傑在旁邊潑冷水：「算錢喔？上次你用 `f64` 算毛球的飼料錢，0.1 加 0.2 算出 0.30000000000000004，你還記得嗎？」

小明決定這次照規矩來：錢一律用整數的「元」，股價用不會算錯的十進位小數。網站的部分，他要用一個長得跟 PHP 的 Laravel 幾乎一樣的 Rust 框架：**Laravel for Rust**。小美的同事寫過一個真正的版本，叫 trade-system，這 30 天就照著它，從零做一個簡化版。

| 故事裡 | 這門課裡 |
| --- | --- |
| 給我 100 萬假的錢 | 每個帳號的 `cash` 一開始是 1,000,000 元 |
| 掛單買股票，收盤後才知道有沒有成交 | 限價委託、收盤後用當天的股價撮合 |
| 扣了多少手續費 | 手續費 0.1425%、賣出加收證交稅 |
| 0.1 加 0.2 算錯 | `f64` 不能精確表示大部分的小數 |
| 錢一律用整數的元 | `i64`，單位是元 |
| 照著真正的版本做簡化版 | 對照 [trade-system](https://github.com/chyhhwen/trade-system) |

## 原理

### 1. 我們要做出什麼

第 29 天結束時，你會有一個這樣的網站：

```text
註冊 → 拿到 1,000,000 元虛擬現金
股票列表 → 搜尋代號、名稱，加入自選股
股票頁 → 填買賣、限價、股數 → 試算費用 → 送出委託
收盤後 → 匯入證交所的收盤價 → 撮合：成交、或沒成交退錢
資產頁 → 現金、委託保留、持股市值、損益
```

背後用到的東西，大概就是任何一個網站後端會遇到的全部：

| 週 | 內容 |
| --- | --- |
| 第一週 | 純 Rust：十進位小數、手續費、撮合規則、日期時區、讀 CSV。還沒有網站，先把規則寫對。 |
| 第二週 | Laravel for Rust 入門：async、路由、模板、MySQL、migration、Model、命令列指令。 |
| 第三週 | 會員與下單：查詢、分頁、表單驗證、註冊登入、transaction 和鎖、授權、多對多。 |
| 第四週 | 結算、排程、HTTP client、測試。 |
| 結業 | 完整的迷你交易系統，再替真正的 trade-system 加一個功能。 |

### 2. Laravel for Rust 是什麼

[Laravel](https://laravel.com) 是 PHP 最流行的網站框架。[Laravel for Rust](https://crates.io/crates/laravel-rust)（套件名稱 `laravel-rust`，程式裡寫 `laravel`）把 Laravel 的用法搬到 Rust：路由、Model、migration、驗證、排程、測試的寫法都跟 Laravel 很像，底下用的是 Rust 的 Axum 和 Tokio。

你不需要會 PHP，也不需要會 Laravel。這門課只假設你上過「從入門到放棄」，會 struct、enum、trait、`Result` 和迭代器。

> 這門課鎖在 `laravel-rust` **0.1.4**，也就是 trade-system 用的版本。框架還在 0.x，之後的版本寫法可能會變；照著課程做的時候，請不要自己升級。

### 3. 安裝工具

**Rust 1.99 以上。** Laravel for Rust 需要比較新的 Rust。上一門課裝的版本可能太舊，先更新：

```text
rustup update
rustc --version
```

`rustc` 要是 1.99 或更新的版本。

**MySQL 8。** 從第 12 天開始要用資料庫。

- Windows：到 [MySQL Installer](https://dev.mysql.com/downloads/installer/) 安裝 MySQL Server 8。安裝時設定 root 的密碼並記下來。
- macOS：`brew install mysql`，再 `brew services start mysql`。
- Ubuntu／Debian：`sudo apt install mysql-server`，再 `sudo service mysql start`。

裝好後確認一下：

```text
mysql --version
```

課程預設用 `root` 帳號、沒有密碼連到 `127.0.0.1` 上的 `passion` 資料庫；第 12 天會教你怎麼在 `.env` 改成你自己的帳號密碼。

**下載課程。** 下載這個 repo 之後，在根目錄跑一次：

```text
cargo check --workspace --all-targets
```

第一次會下載並編譯很多套件，要等幾分鐘。看到 `Finished` 就表示環境沒問題。

### 4. 錢不能用 `f64`

`f64` 是二進位的小數。`0.1`、`0.2`、`4.35` 這些十進位的數字，在二進位裡都是無限循環小數，存進去就已經有一點點誤差：

```rust
let total: f64 = 0.1 + 0.2;
println!("{total}");        // 0.30000000000000004

let price = 4.35_f64;
println!("{}", price * 100.0);           // 434.99999999999994
println!("{}", (price * 100.0) as i64);  // 434，少了 1 分錢
```

誤差平常看不出來，可是一旦轉成整數、比大小、或加總幾萬筆交易，就會差 1 塊錢。算錢的程式差 1 塊錢就是錯的。

這門課的做法跟 trade-system 一樣：

| 東西 | 型別 | 例子 |
| --- | --- | --- |
| 現金、金額、手續費、稅 | `i64`，單位是元 | `1_000_000` |
| 股價 | 十進位小數 `Decimal`（第 2 天） | `152.5` |
| 股數 | `i64` | `1_000` |

台股的錢沒有角和分，手續費、稅都算到元為止，所以「元」用整數剛剛好。股價有小數（152.5 元），明天改用不會算錯的 `Decimal`；今天先用另一個常見的辦法：把股價乘以 100，用「分」存成整數。

### 5. 先乘再除

用整數算 1,000 股、每股 152.5 元（15250 分）值多少元：

```rust
15250 * 1000 / 100   // 152500 元 ✓
15250 / 100 * 1000   // 152000 元 ✗ 先除的話，0.5 元在第一步就被捨掉了
```

整數除法會把小數直接捨去，所以要**先乘、再除**，讓捨去只發生一次，而且發生在最後。

## 對照 trade-system

trade-system 的 README 列出了所有交易規則，這門課第一週會一條一條寫出來：

```text
- 每個帳號一開始有 1,000,000 元台幣虛擬現金。
- 委託都是限價的當日委託。
- 手續費 0.1425%，整股最低 20 元、零股最低 1 元；賣出另收證交稅，普通股 0.3%、ETF 0.1%。
```

使用者的現金存在 `users` 表的 `cash` 欄位，型別是 `big_integer`，也就是 Rust 的 `i64`：

```rust
table.big_integer("cash").default(1_000_000);
```

`src/market.rs` 的 `value` 算「幾股、每股幾元，總共值多少元」，註解寫著「小數無條件捨去」，就是今天題 1 的規則。題 2 的千分位，第 11 天會變成網頁模板裡的 `twd` 篩選器，資產頁的數字都靠它。

## 常見錯誤

### Rust 版本太舊

```text
error: rustc 1.85.0 is not supported by the following package:
  laravel-rust@0.1.4 requires rustc 1.99
```

Laravel for Rust 需要 Rust 1.99 以上。跑 `rustup update` 更新，再用 `rustc --version` 確認。

### 先除再乘，錢變少了

```rust
let value = price_cents / 100 * quantity;   // 152.5 元算成 152 元
```

這不是編譯錯誤，程式跑得好好的，只是答案錯了。這種錯最危險：編譯器幫不了你，只能靠你自己檢查、靠測試（第 27 天）。

### 整數溢位

```text
thread 'main' (8812) panicked at src/main.rs:3:17:
attempt to multiply with overflow
```

`i32` 最大只有 21 億多，每股 3,000 元（300,000 分）× 10,000 股就超過了。錢一律用 `i64`，最大到 9,223,372,036,854,775,807，夠用。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |

### 題 1：用整數算錢

股價用「分」存成整數。寫 `fn value(price_cents: i64, quantity: i64) -> i64`，回傳總共值多少元，不到 1 元的部分無條件捨去。練習檔會先示範 `f64` 的誤差。

參考解答的輸出：

```text
0.1 + 0.2 = 0.30000000000000004
0.1 + 0.2 == 0.3？false
4.35 元換成分：434.99999999999994 → 轉成整數變成 434
1000 股 × 152.50 元 = 152500 元
1000 股 × 152.30 元 = 152300 元
37 股 × 15.25 元 = 564 元
1 股 × 980.00 元 = 980 元
```

37 股 × 15.25 元是 564.25 元，捨去成 564 元。

### 題 2：加上千分位

寫 `fn format_twd(amount: i64) -> String`，每三位數加一個逗號。負數要保留負號。

提示：`amount.unsigned_abs()` 回傳 `u64`，不用擔心 `i64::MIN` 取絕對值會溢位。

參考解答的輸出：

```text
0 → 0
20 → 20
999 → 999
1000 → 1,000
152717 → 152,717
1000000 → 1,000,000
-1786 → -1,786
-9223372036854775808 → -9,223,372,036,854,775,808
```

## 小結

- 這 30 天要用 Laravel for Rust 從零做出一個簡化版的 trade-system：註冊、下單、收盤撮合、資產頁。
- 環境：Rust 1.99 以上、MySQL 8；`laravel-rust` 鎖在 0.1.4。
- `f64` 不能精確表示大部分的十進位小數，不能拿來算錢。錢用 `i64` 的元，股價明天改用 `Decimal`。
- 整數運算要先乘再除，讓捨去只發生在最後一步。

## 延伸閱讀

- [Laravel for Rust 文件](https://docs.rs/laravel-rust/0.1.4/laravel/)（裝好套件後，也可以在 `~/.cargo/registry/src/` 裡找到 `laravel-rust-0.1.4/docs/` 這份完整的說明）
- [What Every Programmer Should Know About Floating-Point Arithmetic](https://floating-point-gui.de/)
- 《Rust 程式設計語言》[3.2 資料型別](https://rust-lang.tw/book-tw/ch03-02-data-types.html)：整數溢位
