# Day 5｜撮合規則：委託什麼時候成交

[← Day 4](../day04/README.md)｜[課程總覽](../README.md)｜[Day 6 →](../day06/README.md)

> 第一週：純 Rust 的交易規則　·　預計 1 小時

## 今天的目標

- 用一天的開盤、最高、最低價，決定一筆限價委託成交在哪個價格，或沒有成交。
- 用 `match` 的 guard（`Side::Buy if ...`）把一串規則排成由上往下的清單。
- 認識「鎖漲停、鎖跌停」，以及 `Decimal` 為什麼要 `.clone()`。

## 生活小故事：二手市集的預算

週末二手市集，小明想買一台二手腳踏車，心裡的價位是「最多 3,000 元」。他把這個預算告訴阿傑，請阿傑幫他去逛。

- 阿傑一到市集，攤主開價 2,800 元，比預算便宜，當場買下，付 2,800。
- 如果一開始開價 3,500，阿傑就等。下午攤主降價到 2,600，代表價格曾經「掉到」3,000 以下，阿傑用 3,000 跟他成交（小明說最多 3,000，阿傑不會多花心思殺價）。
- 如果整天最低也只到 3,200，那就買不到。
- 還有一種情況：一台車大家都在搶，整天只喊一個價、一堆人排隊，賣家根本不愁賣。阿傑就算出得起，也排不到。

小明的迷你交易系統沒有即時行情，只有每天收盤後的「開、高、低、收」。所以它不知道「幾點幾分」價格到了哪裡，只能像阿傑這樣，看一整天的價格範圍來判斷。

| 故事裡 | Rust 裡 |
| --- | --- |
| 「最多 3,000 元」 | `Order { side: Side::Buy, price, .. }` 的限價 |
| 開價比預算便宜，當場買 | `day.open <= self.price` → 開盤價成交 |
| 下午降到預算以下 | `day.low <= self.price` → 限價成交 |
| 整天都沒到預算 | `None` |
| 大家都在搶，排不到 | `day.is_locked_up()` → `None` |

## 原理

### 1. 只看收盤資料能知道什麼

證交所每天收盤後公布每支股票的開盤價、最高價、最低價、收盤價、漲跌和成交股數（第 7 天會讀這份檔案）。我們把它整理成：

```rust
struct DailyPrice {
    open: Decimal,
    high: Decimal,
    low: Decimal,
    close: Decimal,
    change: Decimal, // 跟前一天收盤比，漲（正）或跌（負）多少
    volume: i64,     // 這天成交了幾股
}
```

迷你交易系統的委託都是「當日有效的限價單」：開盤前送出，收盤後拿那天的價格撮合一次，沒成交就作廢。我們假設委託在開盤時就排好隊，所以：

- **買進**：開盤價 ≤ 限價，就用開盤價成交（一開盤就買到，而且比願意付的便宜）。否則看最低價：最低價 ≤ 限價，代表盤中曾經跌到你的價格，用限價成交。
- **賣出**：反過來。開盤價 ≥ 限價，用開盤價；最高價 ≥ 限價，用限價。

這是簡化。真正的撮合要看每一筆成交的先後，同一個價格可能有很多人排在你前面。只有收盤資料的話，這是合理又好懂的近似。

### 2. 不做部分成交

一天只成交了 1,187,000 股，你卻要買 2,000,000 股，不可能全部買到。真實世界會「成交一部分」，但那會讓委託、持股、現金都多出很多狀態。我們選擇最簡單的規則：委託股數比當天成交量多，就整筆不成交。

```rust
if self.quantity > day.volume {
    return None;
}
```

### 3. 鎖漲停、鎖跌停

台股一天最多漲跌 10%（第 29 天會實作這條限制）。如果一開盤就漲到上限、整天都沒有下來，那天的開、高、低、收會是同一個數字。這叫「鎖漲停」：想買的人排了一長串，賣的人很少，新的買單幾乎排不到。鎖跌停則相反，想賣的人排不到。

只看收盤資料，我們用「最高價等於最低價」加上「漲或跌」來判斷：

```rust
impl DailyPrice {
    fn is_locked_up(&self) -> bool {
        self.high == self.low && self.change > Decimal::from(0)
    }
}
```

鎖漲停的那天，就算你的限價比漲停價高，也當作沒買到；鎖跌停的那天，賣單當作沒賣掉。反方向的委託（鎖漲停時賣出）照常成交，因為有一大群人搶著買。

### 4. `match` 的 guard

規則是一條一條由上往下檢查，第一條符合的就是答案。`match` 的每個分支可以在模式後面加 `if 條件`，這叫 guard：

```rust
match self.side {
    Side::Buy if day.is_locked_up() => None,
    Side::Buy if day.open <= self.price => Some(day.open.clone()),
    Side::Buy if day.low <= self.price => Some(self.price.clone()),
    Side::Sell if day.is_locked_down() => None,
    Side::Sell if day.open >= self.price => Some(day.open.clone()),
    Side::Sell if day.high >= self.price => Some(self.price.clone()),
    _ => None,
}
```

讀起來就像規則清單。順序很重要：鎖漲停那一行要在最前面，不然會先被「開盤價 ≤ 限價」接走。

guard 有個代價：編譯器不會去分析 `if` 後面的條件，所以它不知道這些分支加起來有沒有涵蓋所有情況，最後一定要有一個不帶 guard 的分支（這裡是 `_ => None`）。

### 5. 為什麼要 `.clone()`

`fill_price(&self, day: &DailyPrice)` 拿到的是借來的 `day`。`Decimal` 裡面可能存著很大的數字，所以它沒有實作 `Copy`（第 2 天看過），直接寫 `Some(day.open)` 等於想把 `open` 從別人的結構裡搬走，借來的東西不能搬。`.clone()` 複製一份新的回傳，原本的 `day` 不受影響。

## 對照 trade-system

`src/models/daily_price.rs` 判斷鎖漲停、鎖跌停，跟今天的寫法一模一樣：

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

`src/models/order.rs` 的 `fill_price` 多了一個 `market` 參數，因為 trade-system 也交易美股，而美股沒有漲跌停：

```rust
    /// The price this order gets on `day`, or `None` if it doesn't fill. Only Taiwan has price limits to lock a stock.
    pub fn fill_price(&self, day: &DailyPrice, market: Market) -> Option<Decimal> {
        if self.quantity > day.volume {
            return None;
        }

        let has_limits = market == Market::Tw;

        match self.side {
            Side::Buy if has_limits && day.is_locked_up() => None,
            Side::Buy if day.open <= self.price => Some(day.open.clone()),
            Side::Buy if day.low <= self.price => Some(self.price.clone()),
            Side::Sell if has_limits && day.is_locked_down() => None,
            Side::Sell if day.open >= self.price => Some(day.open.clone()),
            Side::Sell if day.high >= self.price => Some(self.price.clone()),
            _ => None,
        }
    }
```

這門課只做台股，所以拿掉 `market` 和 `has_limits`，其餘一行不差。trade-system 旁邊還有 `closing_fill_price`（盤中才下的單只能用收盤價成交）和 `fill_price_now`（用即時五檔報價），是即時行情的功能，不在這門課的範圍。

## 常見錯誤

### 從借來的結構裡搬走 `Decimal`

```rust
Side::Buy if day.open <= self.price => Some(day.open),
```

```text
error[E0507]: cannot move out of `day.open` which is behind a shared reference
  --> src/main.rs:39:57
   |
39 |             Side::Buy if day.open <= self.price => Some(day.open),
   |                                                         ^^^^^^^^ move occurs because `day.open` has type `laravel::numeric::Decimal`, which does not implement the `Copy` trait
   |
help: consider cloning the value if the performance cost is acceptable
   |
39 |             Side::Buy if day.open <= self.price => Some(day.open.clone()),
   |                                                                 ++++++++
```

照編譯器的建議加 `.clone()`。比大小（`day.open <= self.price`）不用 clone，因為比較只是借來看。

### 每個分支都有 guard

```rust
match self.side {
    Side::Buy if day.open <= self.price => Some(day.open.clone()),
    Side::Sell if day.open >= self.price => Some(day.open.clone()),
}
```

```text
error[E0004]: non-exhaustive patterns: `Side::Buy` and `Side::Sell` not covered
  --> src/main.rs:38:15
   |
38 |         match self.side {
   |               ^^^^^^^^^ patterns `Side::Buy` and `Side::Sell` not covered
...
   = note: the matched value is of type `Side`
   = note: match arms with guards don't count towards exhaustivity
```

`Buy` 和 `Sell` 明明都寫了，編譯器還是說沒涵蓋，因為「有 guard 的分支不算數」。補一個 `_ => None`。

### 鎖漲停的檢查放太後面

```rust
Side::Buy if day.open <= self.price => Some(day.open.clone()),
Side::Buy if day.is_locked_up() => None,
```

這會編譯，但鎖漲停時限價 60 的買單會先符合第一行，成交在 54.6。`match` 只走第一個符合的分支，所以「不成交的例外」要放在最前面。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |

兩題都已經寫好 `DailyPrice`、`Order` 和幾天練習用的價格，你只要補 `todo!()`。

### 題 1：買進的撮合規則

寫 `Order::fill_price`，先只處理買進；賣出先回傳 `None`。

參考解答的輸出：

```text
今天：開 100 高 105 低 95 收 102，成交 1000000 股
買 1000 股、限價 103 → 成交在 100
買 1000 股、限價 100 → 成交在 100
買 1000 股、限價 96 → 成交在 96
買 2000 股、限價 95 → 成交在 95
買 1000 股、限價 94.9 → 沒成交
買 2000000 股、限價 103 → 沒成交
```

限價 103 的人用 100 買到，比他願意付的便宜；限價 96 的人剛好買在自己的價格。

### 題 2：賣出、鎖漲停、鎖跌停

替 `DailyPrice` 加上 `is_locked_up`、`is_locked_down`，再把 `fill_price` 補完。

參考解答的輸出：

```text
平常的一天（開 100 高 105 低 95）：Sell 限價 98 → 成交在 100
平常的一天（開 100 高 105 低 95）：Sell 限價 104.5 → 成交在 104.5
平常的一天（開 100 高 105 低 95）：Sell 限價 105.5 → 沒成交
鎖漲停（開 54.6 高 54.6 低 54.6）：Buy 限價 60 → 沒成交
鎖漲停（開 54.6 高 54.6 低 54.6）：Sell 限價 54 → 成交在 54.6
鎖跌停（開 7.95 高 7.95 低 7.95）：Sell 限價 7 → 沒成交
鎖跌停（開 7.95 高 7.95 低 7.95）：Buy 限價 8 → 成交在 7.95
```

鎖漲停那天，賣的人用漲停價賣掉；鎖跌停那天，買的人用跌停價撿到。

## 小結

- 只有收盤資料時，用開盤價和最高、最低價判斷限價單成交在哪裡；股數超過成交量就不成交。
- 最高價等於最低價，再看漲或跌，就是鎖漲停、鎖跌停。
- `match` 的 guard 把規則排成清單，由上往下，第一個符合的算數；有 guard 的分支不算涵蓋，要補 `_`。
- 從借來的結構回傳 `Decimal` 要 `.clone()`，比大小不用。

## 延伸閱讀

- 《Rust 程式設計語言》[18.3 模式語法](https://rust-lang.tw/book-tw/ch18-03-pattern-syntax.html)：「Match Guards 提供額外條件」
- 《Rust 程式設計語言》[4.2 參考與借用](https://rust-lang.tw/book-tw/ch04-02-references-and-borrowing.html)
