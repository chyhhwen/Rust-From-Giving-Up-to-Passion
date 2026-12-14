# Day 4｜看代號分辨股票種類

[← Day 3](../day03/README.md)｜[課程總覽](../README.md)｜[Day 5 →](../day05/README.md)

> 第一週：純 Rust 的交易規則　·　預計 1 小時

## 今天的目標

- 用字串的方法（`trim_end_matches`、`starts_with`、`bytes`）讀懂台股的代號規則。
- 用 `Option` 表示「這個代號我們不交易」。
- 讓股票種類決定升降單位和證交稅率，把前三天的規則接起來。

## 生活小故事：郵遞區號

小美在郵局打工，第一天學長就教她：「看信封上的郵遞區號，1 開頭的是台北，8 開頭的是高雄，9 開頭的是東部和離島。後面如果多了兩碼，就是更細的分區。」小美很快就能一眼把信丟進對的籃子。

台股的代號也有類似的規則。4 位數、不是 0 開頭的，大多是普通股，例如 2301；00 開頭的是 ETF，例如 0050；有些 ETF 後面還多一個英文字母，L 是槓桿型、R 是反向型。91 開頭的是外國公司來台灣掛牌的「存託憑證」，後面有字母的 4 位數，像 2881A，是特別股。

小明的迷你交易系統只想交易兩種東西：普通股和一般的 ETF。為什麼要分？因為它們的規則不一樣：ETF 的升降單位比較細，賣出時的證交稅也比較低（0.1%，普通股是 0.3%）。遇到看不懂、或不打算支援的代號，就乾脆說「不交易」，不要猜。

| 故事裡 | Rust 裡 |
| --- | --- |
| 看郵遞區號丟進對的籃子 | `StockKind::from_code(code)` |
| 兩個籃子：普通股、ETF | `enum StockKind { Common, Etf }` |
| 看不懂的信退回 | 回傳 `None` |
| 後面多了一個英文字母 | `trim_end_matches(['A', 'L', 'R', 'T', 'U'])` |
| 不同籃子的運費不同 | `kind.tick(&price)`、`kind.tax_per_mille()` |

## 原理

### 1. 台股代號的規則（這門課用到的部分）

| 代號 | 例子 | 這門課 |
| --- | --- | --- |
| 4 位數，不是 0、91 開頭 | 2301、1216、8996 | 普通股 `Common` |
| 00 開頭 | 0050、006208 | ETF `Etf` |
| 00 開頭、字尾是 A、L、R、T、U | 00632R（反向）、00631L（槓桿） | ETF `Etf` |
| 91 開頭 | 9105、910322 | 存託憑證，不交易 |
| 4 位數加一個字母 | 2881A | 特別股，不交易 |
| 00 開頭、字尾是 B 等其他字母 | 00710B | 債券 ETF 等，不交易 |
| 其他 6 位數 | 01001T、020011 | REIT、ETN 等，不交易 |

trade-system 就是這樣分的。實際的代號規則更多更細，這裡只需要做到：認得出來的才交易，其他一律不交易。

### 2. `Option`：可能沒有答案

```rust
fn from_code(code: &str) -> Option<StockKind>
```

「這個代號是什麼種類？」有時候答案是「我們不交易這種」。這不是錯誤（不需要告訴使用者哪裡出錯），就只是「沒有」，所以用 `Option`，不用 `Result`。

匯入證交所的資料時（第 7、14 天），一天有一千多筆，`from_code` 回傳 `None` 的就直接跳過。

### 3. 字串的方法

```rust
let code = "00632R";

code.trim_end_matches(['A', 'L', 'R', 'T', 'U']);  // "00632"：去掉字尾這些字元（可以去掉好幾個）
code.starts_with("00");                             // true
code.len();                                         // 6（位元組數；代號都是英數字，剛好等於字數）
code.bytes().all(|b| b.is_ascii_digit());           // false：有一個 R
```

`trim_end_matches` 可以收一個字元陣列，意思是「字尾只要是其中任何一個字元就去掉」。它回傳的是原本字串的一段（`&str`），不會複製。

`bytes().all(...)` 是第一門課第 21 天的迭代器：一個位元組一個位元組檢查，全部都符合才是 `true`。

### 4. `bool::then_some`

```rust
let is_common = code.len() == 4 && code == digits && !code.starts_with('0') && !code.starts_with("91");

is_common.then_some(Self::Common)   // true → Some(Common)，false → None
```

等於

```rust
if is_common { Some(Self::Common) } else { None }
```

最後一步常常是「條件成立就有值，不然就沒有」，`then_some` 讓這件事變成一行。

### 5. 同時比對兩個值

升降單位現在要看兩件事：種類和價位。把兩個值放進 tuple 一起 `match`：

```rust
let cents = match (self, price.to_i64().unwrap_or(i64::MAX)) {
    (Self::Common, ..10) => 1,
    // ...
    (Self::Etf, ..50) => 1,
    (Self::Etf, _) => 5,
};
```

| 種類 | 價位 | 每次跳 |
| --- | --- | --- |
| ETF | 未滿 50 元 | 0.01 元 |
| ETF | 50 元以上 | 0.05 元 |

### 6. 把規則交給種類決定

稅率也是種類決定的：

```rust
impl StockKind {
    fn tax_per_mille(self) -> i64 {
        match self {
            Self::Common => 3,   // 0.3%
            Self::Etf => 1,      // 0.1%
        }
    }
}
```

`Charges::new` 多收一個 `kind`，稅改成 `amount * kind.tax_per_mille() / 1_000`。「普通股的稅率是多少」只寫在一個地方。

## 對照 trade-system

`src/models/stock.rs` 的 `StockKind::from_code`，就是今天的題 1：

```rust
impl StockKind {
    /// Returns `None` for what the app doesn't trade: TDRs, preferred shares, REITs, ETNs, bond ETFs, and ETFs priced
    /// in a foreign currency.
    pub fn from_code(code: &str) -> Option<Self> {
        let digits = code.trim_end_matches(['A', 'L', 'R', 'T', 'U']);

        if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }

        if digits.starts_with("00") {
            return Some(Self::Etf);
        }

        let is_common = code.len() == 4 && code == digits && !code.starts_with('0') && !code.starts_with("91");

        is_common.then_some(Self::Common)
    }
```

註解列出不交易的東西：存託憑證（TDR）、特別股、REIT、ETN、債券 ETF、外幣計價的 ETF。

`tick` 和 `tax_per_mille` 也在同一個 `impl StockKind` 裡。種類存在資料庫 `stocks` 表的 `kind` 欄位（第 12 天），所以每支股票只在匯入時判斷一次。

## 常見錯誤

### 忘了包 `Some`

```text
error[E0308]: mismatched types
 --> src/main.rs:9:16
  |
7 | fn from_code(code: &str) -> Option<StockKind> {
  |                             ----------------- expected `Option<StockKind>` because of return type
8 |     if code.starts_with("00") {
9 |         return StockKind::Etf;
  |                ^^^^^^^^^^^^^^ expected `Option<StockKind>`, found `StockKind`
  |
  = note: expected enum `Option<StockKind>`
             found enum `StockKind`
help: try wrapping the expression in `Some`
  |
9 |         return Some(StockKind::Etf);
  |                +++++              +
```

函式回傳 `Option<StockKind>`，`StockKind::Etf` 本身不是 `Option`。照 `help:` 包一層 `Some`。

### 單引號裝了兩個字

```text
error: character literal may only contain one codepoint
 --> src/main.rs:3:37
  |
3 |     println!("{}", code.starts_with('00'));
  |                                     ^^^^
  |
help: if you meant to write a string literal, use double quotes
```

單引號是一個字元（`char`），雙引號才是字串。`starts_with('0')` 和 `starts_with("00")` 都可以，但 `'00'` 不行。

### 先檢查長度，就漏掉了 ETF

```rust
if code.len() != 4 { return None; }   // ✗ 006208、00632R 都被擋掉了
```

規則的順序很重要。先處理「去掉字尾、是不是數字」，再處理 ETF，最後才是普通股的長度條件。題 1 的輸出列了各種代號，寫完對照一下有沒有漏。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |

### 題 1：看代號分辨股票種類

寫 `StockKind::from_code(code: &str) -> Option<StockKind>`，規則寫在練習檔的註解裡。

參考解答的輸出：

```text
   2301 → Some(Common)
   1216 → Some(Common)
   8996 → Some(Common)
   0050 → Some(Etf)
   0099 → Some(Etf)
 006208 → Some(Etf)
 00632R → Some(Etf)
 00635U → Some(Etf)
 00400A → Some(Etf)
   9105 → None
 910322 → None
  2881A → None
 00710B → None
 01001T → None
 020011 → None
        → None
```

最後一個是空字串。想一想：空字串是在哪一行被擋掉的？

### 題 2：種類決定升降單位和稅率

替 `StockKind` 加上 `tick` 和 `tax_per_mille`，再讓 `Charges::new` 多收一個 `kind` 參數。

參考解答的輸出：

```text
Common 62.35 元：每次跳 0.1 元，不能掛
Etf 62.35 元：每次跳 0.05 元，可以掛
Common 35.12 元：每次跳 0.05 元，不能掛
Etf 35.12 元：每次跳 0.01 元，可以掛
Buy 1000 股 Common @ 62.35：Charges { amount: 62350, fee: 88, tax: 0 }
Sell 1000 股 Common @ 62.35：Charges { amount: 62350, fee: 88, tax: 187 }
Buy 1000 股 Etf @ 62.35：Charges { amount: 62350, fee: 88, tax: 0 }
Sell 1000 股 Etf @ 62.35：Charges { amount: 62350, fee: 88, tax: 62 }
```

同樣 62.35 元，ETF 可以掛、普通股不行；賣出的稅差了三倍。

## 小結

- 「沒有答案」用 `Option`：不交易的代號回傳 `None`，匯入時跳過。
- `trim_end_matches`、`starts_with`、`bytes().all(...)` 足夠應付代號規則；規則的順序很重要。
- `bool::then_some` 把「條件成立才有值」寫成一行。
- 規則交給種類決定（`kind.tick`、`kind.tax_per_mille`），每條規則只寫在一個地方。

## 延伸閱讀

- 《Rust 程式設計語言》[8.2 字串](https://rust-lang.tw/book-tw/ch08-02-strings.html)
- 《Rust 程式設計語言》[6.1 定義列舉](https://rust-lang.tw/book-tw/ch06-01-defining-an-enum.html)：`Option`
- [`str::trim_end_matches`](https://doc.rust-lang.org/std/primitive.str.html#method.trim_end_matches)、[`bool::then_some`](https://doc.rust-lang.org/std/primitive.bool.html#method.then_some)
