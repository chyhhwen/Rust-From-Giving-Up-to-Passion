# Day 7｜讀證交所的收盤資料，模擬一週

[← Day 6](../day06/README.md)｜[課程總覽](../README.md)｜[Day 8 →](../day08/README.md)

> 第一週：純 Rust 的交易規則　·　預計 1 小時

## 今天的目標

- 用 `csv` 和 `serde` 把證交所格式的 CSV 讀成 struct。
- 用 `laravel::Result` 和 `?` 處理「檔案可能壞掉」的每一個地方。
- 把第一週的規則全部接起來：讀五天的股價，撮合一週的委託，算出最後剩多少錢。

## 生活小故事：班級通訊錄

小美當班代，老師給她一份全班的 Excel 匯出檔，第一列是欄位名稱「座號、姓名、電話、家長」，下面每一列是一個同學。她要做的是：

1. 看第一列，知道每一欄是什麼。
2. 一列一列讀，把轉學生（座號後面有個 T）跳過。
3. 有人電話那格是空的，就記成「沒有電話」，不能隨便填 0。
4. 如果某一列格式亂掉，要知道是第幾列，回去問老師，而不是假裝沒看到。

讀證交所的收盤資料是一樣的事。

| 故事裡 | Rust 裡 |
| --- | --- |
| 第一列的欄位名稱 | `#[serde(rename = "收盤價")]` |
| 一列一列讀 | `csv::Reader::deserialize::<Quote>()` |
| 跳過轉學生 | `StockKind::from_code` 回傳 `None` 就 `continue` |
| 電話是空的 | 收盤價是空字串 → `price: None` |
| 回去問老師第幾列 | `?` 把錯誤往上傳，`context` 加上說明 |

## 原理

### 1. 證交所的檔案長什麼樣子

臺灣證券交易所每天收盤後在開放資料平台公布「上市個股日成交資訊」，CSV 格式，第一列是欄位名稱：

```text
日期,證券代號,證券名稱,成交股數,成交金額,開盤價,最高價,最低價,收盤價,漲跌價差,成交筆數
1151201,2301,小島半導體,25300000,24958450000,984,994,975,989,9,28111
```

課程的 [`data`](../data/) 資料夾放了五天的練習檔（`practice-1.csv`～`practice-5.csv`），格式和證交所一樣，但**公司名稱和數字都是編的**，只是為了練習。真正的檔案第 26 天才會下載。

這五天裡藏了幾種情況：2603 藍鯨航運第二天鎖漲停、6201 小確幸生技第二天鎖跌停、1216 好食食品第三天沒有成交（價格欄是空的）、00999B 練習債券和 9105 練習存託憑證是我們不交易的代號。

### 2. `serde` 把一列變成 struct

`serde` 是 Rust 最常用的「轉換格式」函式庫。在 struct 上加 `#[derive(Deserialize)]`，`csv` 就能照著欄位名稱把每一列填進去。欄位名稱是中文，就用 `rename`：

```rust
#[derive(Deserialize)]
struct Quote {
    #[serde(rename = "日期")]
    date: String,
    #[serde(rename = "收盤價")]
    close: String,
    // ...
}
```

CSV 裡多出來的欄位（例如成交金額）沒寫在 struct 裡，就會被忽略。

為什麼價格是 `String`，不直接寫 `Decimal`？因為 csv 在轉數字時會先經過浮點數，第 1 天說過，浮點數存不準價格。先讀成文字，再用 `text.parse::<Decimal>()` 自己轉，就一位小數都不會跑掉。

### 3. `laravel::Result` 和 `?`

第 6 天在回傳 `Option` 的函式裡用了 `?`。讀檔案的時候，我們不只想知道「失敗了」，還想知道為什麼，所以改成回傳 `laravel::Result<T>`。

`laravel::Result<T>` 就是 `Result<T, laravel::Error>`。`laravel::Error` 可以裝下幾乎任何錯誤（讀檔失敗、CSV 格式不對、數字讀不懂），所以每個可能失敗的地方都能直接接 `?`：

```rust
let number: i32 = text.parse()?;                  // ParseIntError
let year = i16::try_from(number / 10_000 + 1911)?; // TryFromIntError
let date = Date::new(year, month, day)?;          // Jiff 的 Error
```

錯誤往上傳的時候，加一句人看得懂的說明。`laravel::ErrorContext` 這個 trait 提供 `context` 和 `with_context`：

```rust
let quote = quote.context("股價檔的格式不對")?;
text.parse::<Decimal>().with_context(|| format!("{} 的價格 {text:?} 不對", quote.code))?
```

`with_context` 接的是一個 closure，只有真的出錯時才會執行 `format!`。

要自己產生一個錯誤，用 `laravel::Error::msg("...")`。

`main` 也可以回傳 `laravel::Result<()>`，裡面就能用 `?`；出錯的話程式會印出錯誤然後結束。

### 4. 找到資料夾

`cargo run` 可能在 `day07` 裡跑，也可能在整個課程的最上層跑，相對路徑 `../data` 不一定找得到。`env!("CARGO_MANIFEST_DIR")` 在編譯時就會變成 `day07` 資料夾的完整路徑，從它出發就不會錯：

```rust
let path = format!("{}/../data/{name}", env!("CARGO_MANIFEST_DIR"));
```

### 5. 一週的模擬

題 2 把第一週接起來：讀一天的股價 → 找出交易日是這天的委託 → 用第 5 天的 `fill_price` 撮合 → 用第 3、4 天的 `Charges` 算錢 → 更新現金。沒有成交的委託當天就作廢（當日有效）。

這就是迷你交易系統的心臟。第二週開始，我們把它搬進 Laravel：委託存在資料庫、股價每天自動下載、撮合由排程執行、結果顯示在網頁上。

## 對照 trade-system

`src/actions/prices.rs` 的 `Quote` 和題 1 一樣，連「數字先當文字讀」的理由都寫在註解裡：

```rust
// The fields stay text because the csv crate reads numbers as floats, which can't hold every price exactly.
#[derive(Deserialize)]
struct Quote {
    #[serde(rename = "日期")]
    date: String,
    #[serde(rename = "證券代號")]
    code: String,
```

讀檔的迴圈也一樣，只是 trade-system 直接讀下載回來的內容（第 26 天），讀完存進資料庫（第 14 天）：

```rust
    for quote in csv::Reader::from_reader(response.text().as_bytes()).deserialize::<Quote>() {
        let quote = quote.context("the price file isn't in the expected format")?;

        if let Some(kind) = StockKind::from_code(&quote.code) {
            quotes.push((quote, kind));
        }
    }
```

## 常見錯誤

### 忘了 `rename`

```rust
#[derive(Deserialize)]
struct Quote {
    date: String, // 少了 #[serde(rename = "日期")]
    // ...
}
```

這會編譯，執行時才失敗：

```text
Error: Error { status: 500, type: "csv::error::Error", context: [Message("股價檔的格式不對")], error: CSV deserialize error: record 1 (line: 1, byte: 125): missing field `date`, location: Some(Location { file: "src/main.rs", line: 15, column: 27 }) }
```

錯誤裡有我們加的說明（`股價檔的格式不對`）、CSV 的位置，以及哪一行程式出錯。`status: 500` 是給網站用的，第 10 天會看到它的用途。

### 在 `main` 裡用 `?`，但 `main` 沒有回傳 `Result`

```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:2:64
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let csv = std::fs::read_to_string("../data/practice-1.csv")?;
  |                                                                ^ cannot use the `?` operator in a function that returns `()`
```

改成 `fn main() -> laravel::Result<()>`，最後加 `Ok(())`。

### 把空的價格當成錯誤

第三天的 1216 好食食品沒有成交，價格欄全是空的。如果直接 `"".parse::<Decimal>()?`，整個檔案都會讀失敗，其他股票也跟著讀不到。一支股票沒成交不是錯誤，所以先看收盤價是不是空的，是的話 `price` 就是 `None`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |

### 題 1：讀證交所的收盤資料

寫 `read(csv)`，回傳日期和我們交易的每支股票。`main` 讀的是 `practice-3.csv`。

參考解答的輸出：

```text
2026-12-03 共 8 支我們交易的股票
2301 小島半導體（Common）：收 985（-15），成交 25574000 股
2302 山海電子（Common）：收 156.0（3.5），成交 8394000 股
2603 藍鯨航運（Common）：收 56.7（2.1），成交 31774000 股
2881 千里金控（Common）：收 88.9（-0.3），成交 12674000 股
1216 好食食品（Common）：今天沒有成交
3008 遠望光學（Common）：收 2210（30），成交 412000 股
6201 小確幸生技（Common）：收 7.79（-0.16），成交 1324000 股
0099 練習台灣五十（Etf）：收 62.80（-0.35），成交 10144000 股
```

00999B 和 9105 沒有出現，因為 `from_code` 回傳 `None`；1216 有出現，但沒有價格。

### 題 2：一週的模擬撮合

寫 `settle`，用一天的股價撮合交易日是這天的委託。

參考解答的輸出：

```text
2026-12-01（Tuesday）
2026-12-02（Wednesday）
  買 1000 股 2302 山海電子，限價 151 → 成交在 150.5，付出 150,714
  買 1000 股 2603 藍鯨航運，限價 56 → 沒成交，委託作廢
2026-12-03（Thursday）
  買 1000 股 1216 好食食品，限價 78 → 今天沒有成交，委託作廢
  買 500 股 0099 練習台灣五十，限價 62.7 → 成交在 62.7，付出 31,394
2026-12-04（Friday）
  賣 1000 股 2302 山海電子，限價 157 → 成交在 157，拿到 156,306
2026-12-07（Monday）
  賣 500 股 0099 練習台灣五十，限價 62.8 → 成交在 62.8，拿到 31,325
一週後現金 1,005,523，賺了 5,523
```

一一對照第 5 天的規則：2302 開盤 150.5 比限價 151 便宜，用開盤價買到；2603 那天鎖漲停；1216 那天沒有成交；0099 開盤 63.15 比限價高，但最低到 62.60，用限價 62.7 買到；賣出的兩筆都是盤中漲到限價才成交。

## 小結

- `#[derive(Deserialize)]` 加 `#[serde(rename = "...")]`，`csv` 就能把中文欄位讀進 struct；價格先讀成文字再轉 `Decimal`。
- `laravel::Result` 能裝下各種錯誤，`?` 往上傳，`context`、`with_context` 補上說明。
- 「沒有成交」不是錯誤，是 `None`。
- 第一週完成：交易規則全部是純 Rust 函式。下週開始把它們放進 Laravel。

## 延伸閱讀

- 《Rust 程式設計語言》[9.2 可復原的錯誤與 Result](https://rust-lang.tw/book-tw/ch09-02-recoverable-errors-with-result.html)
- [csv 教學（英文）](https://docs.rs/csv/latest/csv/tutorial/index.html)
- [serde 的欄位屬性（英文）](https://serde.rs/field-attrs.html)
