# Day 3｜手續費與證交稅

[← Day 2](../day02/README.md)｜[課程總覽](../README.md)｜[Day 4 →](../day04/README.md)

> 第一週：純 Rust 的交易規則　·　預計 1 小時

## 今天的目標

- 用 `enum Side` 表示買進、賣出，用 `struct Charges` 把一筆交易的三種錢放在一起。
- 寫出台股的手續費和證交稅規則，包括「最低收多少」。
- 算出買進要付多少、賣出拿回多少，以及「股價要漲多少才不會賠」。

## 生活小故事：搭計程車的跳表

小美第一次搭計程車去上班，路程很短，跳表只跳到 70 元，下車時司機卻收了 85 元。司機說：「小姐，起跳就是 85 喔。」小美這才知道，有些費用有「最低收費」：算出來再少，也要收到某個數字。

她下單買股票時也遇到一樣的事。買 1,000 股、每股 10 元，成交金額 10,000 元，手續費 0.1425% 算出來是 14.25 元，券商卻收了 20 元：整股的手續費最低 20 元。買零股的最低則是 1 元。

更讓她意外的是賣出：除了手續費，還要被扣證交稅。她算了一下，100 元買進的股票，漲到 100.5 元賣掉竟然還是賠錢，要漲到 101 元才有賺。阿傑說：「所以短線進出很傷，手續費和稅一來一回就吃掉快 0.6%。」

| 故事裡 | Rust 裡 |
| --- | --- |
| 買進或賣出 | `enum Side { Buy, Sell }` |
| 一張收據上的成交金額、手續費、稅 | `struct Charges { amount, fee, tax }` |
| 起跳 85 元 | `.max(minimum_fee)` |
| 賣出才要繳稅 | `match side { Side::Sell => ..., Side::Buy => 0 }` |
| 買進總共付多少、賣出拿回多少 | `cost()`、`proceeds()` |
| 要漲到 101 元才有賺 | 題 2 的 `break_even` |

## 原理

### 1. 台股的費用規則

| 項目 | 規則 | 例子：1,000 股 × 152.5 元 |
| --- | --- | --- |
| 成交金額 | 價格 × 股數，小數捨去 | 152,500 元 |
| 手續費 | 成交金額 × 0.1425%，小數捨去；整股最低 20 元、零股最低 1 元 | 217 元 |
| 證交稅 | 只有賣出才收：普通股 0.3%、ETF 0.1%，小數捨去 | 賣出 457 元 |

「整股」是 1,000 股以上（1,000 的倍數），「零股」是 1～999 股。很多券商的手續費會打折，這門課跟 trade-system 一樣用原價，不打折。

### 2. 用 enum 表示買賣

買或賣只有兩種可能，用 `enum` 比用 `bool`（`is_buy: true`）清楚，也比用文字（`"buy"`）安全：打錯字編譯器會告訴你。

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
enum Side {
    Buy,
    Sell,
}
```

`Copy`：`Side` 很小，複製比借用方便，傳進函式後外面還能繼續用。

證交稅只有賣出才有，用 `match` 一次處理兩種情況：

```rust
let tax = match side {
    Side::Buy => 0,
    Side::Sell => amount * 3 / 1_000,
};
```

`match` 一定要處理每一種情況。之後如果有人加了 `Side::Short`（放空），每一個沒處理到的 `match` 都會編譯失敗，不會默默算錯。

### 3. 把三種錢放進一個 struct

```rust
#[derive(Debug, PartialEq)]
struct Charges {
    amount: i64,
    fee: i64,
    tax: i64,
}
```

一筆交易的三種錢總是一起出現：試算的時候、成交的時候、記帳的時候。用 struct 包起來，函式就不用回傳 `(i64, i64, i64)` 讓人猜哪個是哪個。

### 4. 百分比用整數算

0.1425% = 1425 / 1,000,000，0.3% = 3 / 1,000。跟第 1 天一樣，先乘再除：

```rust
let fee = amount * 1_425 / 1_000_000;   // 152500 × 1425 / 1000000 = 217
```

`amount * 0.001425` 會編譯失敗：`i64` 不能乘小數。這是好事，Rust 逼你決定要怎麼捨去。

### 5. 最低收費：`max`

```rust
let minimum_fee = if quantity < 1_000 { 1 } else { 20 };
let fee = (amount * 1_425 / 1_000_000).max(minimum_fee);
```

`a.max(b)` 回傳兩個裡比較大的那個。算出來 14 元，`14.max(20)` 是 20。

### 6. `cost` 和 `proceeds`

```rust
impl Charges {
    fn cost(&self) -> i64 { self.amount + self.fee }                // 買進要付的錢
    fn proceeds(&self) -> i64 { self.amount - self.fee - self.tax } // 賣出拿到的錢
}
```

資料和「拿資料算出來的東西」放在一起：用到 `Charges` 的地方都呼叫 `charges.cost()`，不會有人在某個角落忘記加手續費。

## 對照 trade-system

`src/models/order.rs` 的 `Charges` 幾乎跟今天一樣，只是證交稅的稅率交給股票種類決定（第 4 天）：

```rust
impl Charges {
    /// A Taiwanese broker's 0.1425% fee and, on a sale, the securities transaction tax, in whole NT dollars.
    pub fn taiwan(side: Side, kind: StockKind, price: &Decimal, quantity: i64) -> Self {
        let amount = Market::Tw.value(price, quantity);
        let minimum_fee = if quantity < 1_000 { 1 } else { 20 };

        Self {
            amount,
            fee: (amount * 1_425 / 1_000_000).max(minimum_fee),
            tax: match side {
                Side::Buy => 0,
                Side::Sell => amount * kind.tax_per_mille() / 1_000,
            },
        }
    }

    pub fn cost(&self) -> i64 { self.amount + self.fee }
    pub fn proceeds(&self) -> i64 { self.amount - self.fee - self.tax }
}
```

trade-system 還有美股（`Market::Us`），所以台股的版本叫 `taiwan`。這門課只做台股，第 18 天搬進專案時叫它 `Charges::new`。

`Charges` 會用在三個地方：試算頁顯示費用、下單時保留 `cost()` 的現金、成交時記下實際的手續費和稅。三個地方用同一個函式，數字才會對得起來。

## 常見錯誤

### `match` 少了一種情況

```text
error[E0004]: non-exhaustive patterns: `Side::Buy` not covered
  --> src/main.rs:8:11
   |
 8 |     match side {
   |           ^^^^ pattern `Side::Buy` not covered
   |
note: `Side` defined here
  --> src/main.rs:2:6
   |
 2 | enum Side {
   |      ^^^^
 3 |     Buy,
   |     --- not covered
```

只寫了 `Side::Sell` 的稅。補上 `Side::Buy => 0`。不要用 `_ => 0` 偷懶：以後加了新的 `Side`，`_` 會讓它默默變成 0。

### 整數乘小數

```text
error[E0277]: cannot multiply `i64` by `{float}`
 --> src/main.rs:3:22
  |
3 |     let fee = amount * 0.001425;
  |                      ^ no implementation for `i64 * {float}`
```

Rust 不會自動把整數轉成小數。照今天的寫法：`amount * 1_425 / 1_000_000`。

### 最低手續費寫反

```rust
let fee = (amount * 1_425 / 1_000_000).min(20);   // ✗ 變成「最多 20 元」
```

`min` 和 `max` 很容易搞反。記法：「最低收 20」是「至少 20」，要取兩者中**大**的，所以是 `max`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |

### 題 1：手續費與證交稅

寫 `Charges::new(side, price, quantity)`。`value`（價格 × 股數，小數捨去）已經寫好了。

參考解答的輸出：

```text
Buy 1000 股 @ 152.5 → Charges { amount: 152500, fee: 217, tax: 0 }
Sell 1000 股 @ 152.5 → Charges { amount: 152500, fee: 217, tax: 457 }
Buy 1000 股 @ 10 → Charges { amount: 10000, fee: 20, tax: 0 }
Buy 3 股 @ 980 → Charges { amount: 2940, fee: 4, tax: 0 }
Sell 37 股 @ 15.25 → Charges { amount: 564, fee: 1, tax: 1 }
Buy 10000 股 @ 2215 → Charges { amount: 22150000, fee: 31563, tax: 0 }
```

第三行：手續費算出來是 14 元，整股最低 20 元。第五行：37 股是零股，手續費 0.8 元捨去後是 0，最低 1 元。

### 題 2：要漲多少才不會賠？

替 `Charges` 加上 `cost()` 和 `proceeds()`，再寫 `fn break_even(price: &Decimal, quantity: i64) -> Decimal`：用 `price` 買進後，最低要賣多少錢，拿回來的錢才會比付出去的多。從買進價開始，每次加一個升降單位，直到 `proceeds() > cost()`。

提示：升降單位要用「現在的賣價」算。從 99.9 元往上加，過了 100 元就要改成一次加 0.5 元。

參考解答的輸出：

```text
100 元買 1000 股 → 至少要賣 101.0 元（漲 1.00%）
152.5 元買 1000 股 → 至少要賣 153.5 元（漲 0.66%）
9.5 元買 1000 股 → 至少要賣 9.57 元（漲 0.74%）
48.3 元買 1 股 → 至少要賣 51.00 元（漲 5.59%）
980 元買 2000 股 → 至少要賣 986 元（漲 0.61%）
```

買 1 股時，手續費最低 1 元，一來一回就是 2 元，對一支 48 元的股票來說是 4%。零股的最低手續費很傷，這就是為什麼很多人存股會等湊到一定金額再買。

## 小結

- 買賣用 `enum Side`，`match` 會逼你處理每一種情況；不要用 `_` 偷懶。
- 一筆交易的成交金額、手續費、稅放進 `struct Charges`，`cost()`、`proceeds()` 讓每個地方用同一套算法。
- 百分比用整數「先乘再除」，最低收費用 `max`。
- 一買一賣的手續費加稅大約是 0.6%，股價要漲超過這個數字才有賺。

## 延伸閱讀

- 《Rust 程式設計語言》[6.1 定義列舉](https://rust-lang.tw/book-tw/ch06-01-defining-an-enum.html)、[6.2 match 控制流](https://rust-lang.tw/book-tw/ch06-02-match.html)
- 《Rust 程式設計語言》[5.3 方法語法](https://rust-lang.tw/book-tw/ch05-03-method-syntax.html)
