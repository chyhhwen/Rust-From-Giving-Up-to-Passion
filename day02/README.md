# Day 2｜Decimal 與升降單位

[← Day 1](../day01/README.md)｜[課程總覽](../README.md)｜[Day 3 →](../day03/README.md)

> 第一週：純 Rust 的交易規則　·　預計 1 小時

## 今天的目標

- 用 Laravel for Rust 的 `Decimal` 存股價，算出跟手算一模一樣的結果。
- 寫出證交所的「升降單位」規則：每個價位，價格一次能跳多少。
- 用 `Result` 檢查一個委託價合不合規定。

## 生活小故事：菜市場的價目牌

小美陪阿嬤去菜市場。阿嬤指著價目牌說：「你看，高麗菜一斤 35 元，可是牛肉是一兩 120 元。便宜的東西算到 1 塊錢，貴的東西就 5 塊、10 塊在跳，沒有人會說牛肉一兩 121 元。」

小美回家查了一下，發現台股也是這樣：10 元以下的股票，價格一次跳 0.01 元；1,000 元以上的股票，一次跳 5 元。這叫「升降單位」。掛單買一支 152 元的股票，價格只能是 152、152.5、153……不能掛 152.3 元。

小明昨天說錢要用整數的元，可是股價有小數。他問：「那 152.5 元怎麼存？乘 100 變成分嗎？」阿傑說：「那 ETF 有的跳 0.01、有的跳 0.05，你每個地方都要記得乘除 100，總有一天會忘記。」最後他們決定用一種專門存十進位小數的型別：`Decimal`。`152.5` 存進去就是 152.5，不多不少。

| 故事裡 | Rust 裡 |
| --- | --- |
| 價目牌上的價格 | `Decimal`，例如 `"152.5".parse()` |
| 便宜的跳 1 塊，貴的跳 5 塊 | 升降單位 `tick(&price)` |
| 不會有人說一兩 121 元 | `(price / tick).is_integer()` 不是整數就不合規定 |
| 乘 100 變成分，總有一天會忘記 | 用 `Decimal` 直接存十進位小數 |

## 原理

### 1. `Decimal`：十進位小數

`laravel::numeric::Decimal` 是十進位的小數，`0.1` 就是 0.1，加起來不會變成 `0.30000000000000004`：

```rust
use laravel::numeric::Decimal;

let a: Decimal = "0.1".parse()?;
let b: Decimal = "0.2".parse()?;
println!("{}", a + b);            // 0.3

let price: Decimal = "152.5".parse()?;
let quantity = Decimal::from(1000);
println!("{}", price * quantity); // 152500.0
```

建立 `Decimal` 的方法：

| 寫法 | 說明 |
| --- | --- |
| `"152.5".parse::<Decimal>()` | 從文字解析，最常用。表單、CSV、資料庫進來的都是文字。 |
| `Decimal::from(1000)` | 從整數轉過來。 |
| ~~`Decimal::from(152.5)`~~ | 不行：`f64` 本身就不精確，見「常見錯誤」。 |

`Decimal` 會記得小數有幾位：`"152.50"` 印出來還是 `152.50`，但 `"152.50" == "152.5"` 比較起來是相等的。`normalized()` 會去掉後面多餘的 0。

### 2. 運算與比較

`Decimal` 支援 `+ - * /` 和 `< <= > >=`，但兩邊都要是 `Decimal`：

```rust
if price > Decimal::from(0) { /* ... */ }
let ticks = &price / &tick;   // 借用：price 和 tick 之後還能用
```

`Decimal` 裡面存的是一個可以任意長的數字，所以它不是 `Copy`。`price / tick` 會把兩個值都 move 走；後面還要用的話，在前面加 `&`，借用就好。

常用的方法：

| 方法 | 說明 | 例子 |
| --- | --- | --- |
| `to_i64()` | 捨去小數轉成整數，放不下回傳 `None` | `49.95` → `Some(49)` |
| `is_integer()` | 小數部分是不是 0 | `305.0` → `true` |
| `fractional_digit_count()` | 小數有幾位 | `9.999` → `3` |
| `with_scale(2)` | 固定成兩位小數 | `150.5` → `150.50` |
| `normalized()` | 去掉後面多餘的 0 | `152.50` → `152.5` |

### 3. 升降單位

證交所的升降單位（普通股）：

| 價位 | 每次跳 |
| --- | --- |
| 未滿 10 元 | 0.01 元 |
| 10 元～未滿 50 元 | 0.05 元 |
| 50 元～未滿 100 元 | 0.1 元 |
| 100 元～未滿 500 元 | 0.5 元 |
| 500 元～未滿 1,000 元 | 1 元 |
| 1,000 元以上 | 5 元 |

用 `match` 寫範圍很自然。先用 `to_i64()` 把價格的小數捨去，再比大小：

```rust
let cents = match price.to_i64().unwrap_or(i64::MAX) {
    ..10 => 1,      // 小於 10
    ..50 => 5,
    // ...
    _ => 500,
};
```

`..10` 是「小於 10」的範圍模式。從小到大排，`match` 會停在第一個符合的分支，所以第二行的 `..50` 其實只會收到 10～49。

### 4. 合不合規定：除得盡嗎？

「152.3 元是不是 0.5 元的倍數？」就是「152.3 ÷ 0.5 是不是整數」：

```rust
(&price / &tick).is_integer()   // 152.3 / 0.5 = 304.6 → false
```

用 `f64` 做這件事會很痛苦：`152.5 / 0.5` 在 `f64` 剛好是 305，可是換成別的數字，可能算出 304.99999999999994。用 `Decimal` 就沒有這個問題。

## 對照 trade-system

`src/models/stock.rs` 的 `StockKind::tick` 就是今天的題 1，多了一個「ETF 的升降單位不一樣」（第 4 天會加上）：

```rust
pub fn tick(self, price: &Decimal) -> Decimal {
    let cents = match (self, price.to_i64().unwrap_or(i64::MAX)) {
        (Self::Common, ..10) => 1,
        (Self::Common, ..50) => 5,
        (Self::Common, ..100) => 10,
        (Self::Common, ..500) => 50,
        (Self::Common, ..1_000) => 100,
        (Self::Common, _) => 500,
        (Self::Etf, ..50) => 1,
        (Self::Etf, _) => 5,
    };

    Decimal::from(cents) / Decimal::from(100)
}
```

下單時的檢查在 `src/http/handlers/orders.rs` 的 `NewOrder::check`，跟題 2 一樣用 `is_integer` 判斷：

```rust
let tick = stock.tick(&self.price);

if !(&self.price / &tick).is_integer() {
    invalid!(price => format!("這個價位的價格要是 {tick} 元的倍數。"));
}
```

`invalid!` 是 Laravel for Rust 的寫法，意思是「回傳一個表單驗證錯誤」，第 16 天會學。現在你可以把它當成 `return Err(...)`。

## 常見錯誤

### 拿 `Decimal` 跟整數比

```text
error[E0308]: mismatched types
 --> src/main.rs:5:16
  |
5 |     if price > 0 {
  |        -----   ^ expected `Decimal`, found integer
  |        |
  |        expected because this is `laravel::numeric::Decimal`
```

比較的兩邊型別要一樣。寫成 `price > Decimal::from(0)`。

### 除完之後 `price` 不見了

```text
error[E0382]: borrow of moved value: `price`
 --> src/main.rs:7:16
  |
4 |     let price: Decimal = "152.5".parse().unwrap();
  |         ----- move occurs because `price` has type `laravel::numeric::Decimal`, which does not implement the `Copy` trait
5 |     let tick: Decimal = "0.5".parse().unwrap();
6 |     let ticks = price / tick;
  |                 ------------ `price` moved due to usage in operator
7 |     println!("{price} 是 {ticks} 個 {tick}");
  |                ^^^^^ value borrowed here after move
```

`help:` 建議 `clone()`，但更好的寫法是借用：`&price / &tick`。`Decimal` 對 `&Decimal` 也實作了 `/`，不用複製。

### 用 `f64` 建立 `Decimal`

```text
error[E0277]: the trait bound `laravel::numeric::Decimal: From<{float}>` is not satisfied
 --> src/main.rs:4:17
  |
4 |     let price = Decimal::from(152.5);
  |                 ^^^^^^^ the trait `From<{float}>` is not implemented for `laravel::numeric::Decimal`
```

這是故意的：`152.5` 寫進程式的那一刻就已經是 `f64`，誤差已經在裡面了。用文字 `"152.5".parse()`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |

### 題 1：升降單位

寫 `fn tick(price: &Decimal) -> Decimal`，回傳普通股在這個價位的升降單位。

提示：先決定是「幾分錢」，最後再用 `Decimal::from(分) / Decimal::from(100)` 換成元。

參考解答的輸出：

```text
   9.99 元 → 每次跳 0.01 元
     10 元 → 每次跳 0.05 元
  49.95 元 → 每次跳 0.05 元
     50 元 → 每次跳 0.1 元
  152.5 元 → 每次跳 0.5 元
  499.5 元 → 每次跳 0.5 元
    500 元 → 每次跳 1 元
    980 元 → 每次跳 1 元
   1000 元 → 每次跳 5 元
   2215 元 → 每次跳 5 元
```

### 題 2：檢查委託價

寫 `fn check_price(price: &Decimal) -> Result<(), String>`：不大於 0、超過兩位小數、不是升降單位的倍數，各回傳不同的錯誤訊息。`tick` 已經幫你寫好了。

提示：`"152.50"` 的 `fractional_digit_count()` 是 2，`"9.999"` 是 3。想想 `"1.500"` 這種「三位小數但最後是 0」的輸入該不該擋。

參考解答的輸出：

```text
  152.5 → Ok(())
  152.3 → Err("這個價位的價格要是 0.5 元的倍數。")
 152.50 → Ok(())
      0 → Err("價格要大於 0。")
     -5 → Err("價格要大於 0。")
  9.999 → Err("價格最多兩位小數。")
  49.95 → Ok(())
  49.97 → Err("這個價位的價格要是 0.05 元的倍數。")
   1005 → Ok(())
   1003 → Err("這個價位的價格要是 5 元的倍數。")
```

## 小結

- 股價用 `Decimal`：從文字 `parse()` 建立，不要從 `f64` 建立。
- `Decimal` 不是 `Copy`，運算時用 `&a / &b` 借用，後面才能繼續用。
- 升降單位依價位而不同；「是不是倍數」就是「除完是不是整數」。
- 規則一樣的地方（題 2 的訊息），之後會直接搬進網站的表單驗證。

## 延伸閱讀

- 臺灣證券交易所網站的「交易制度」說明：升降單位、漲跌幅（第 29 天會用到）
- `laravel-rust-0.1.4/docs/validation.md` 裡的 `decimal` 驗證規則（第 16 天會用到）
- 《Rust 程式設計語言》[18.3 模式語法](https://rust-lang.tw/book-tw/ch18-03-pattern-syntax.html)：範圍模式
