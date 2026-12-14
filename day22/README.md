# Day 22｜收盤撮合：買進成交

[← Day 21](../day21/README.md)｜[課程總覽](../README.md)｜[Day 23 →](../day23/README.md)

> 第四週：結算、排程和測試　·　預計 1 小時

## 今天的目標

- 收盤後，用當天的股價撮合等待中的買進委託。
- 成交時在一個 transaction 裡改三個地方：持股、現金、委託。
- 用 `first_or_create` 處理「第一次買這支股票」。

## 生活小故事：代購回來結帳

小美請阿傑去市集幫她買腳踏車，先給阿傑 3,000 元（就是她說的最高價），阿傑寫在小本子上：「小美，腳踏車，預付 3,000」。

傍晚阿傑回來：

- 買到了，花 2,800。阿傑把車交給小美，退她 200 元，在本子上那一行打勾，寫「2,800 成交」。
- 小美的倉庫裡本來沒有腳踏車，所以先清出一格寫「腳踏車 0 台」，再改成 1 台。下次再買，就直接在同一格加上去。
- 沒買到，本子那一行就先留著。（要不要退錢，明天再說。）

交車、退錢、打勾這三件事要一起做完。只交車沒退錢，或打了勾卻沒交車，帳就對不起來。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 預付的 3,000 | `order.reserved` |
| 實際花的 2,800 | `charges.cost()` |
| 退 200 | `user.add_cash(order.reserved - charges.cost())` |
| 倉庫裡的一格 | `holdings` 的一列 |
| 沒有就先清出一格 | `Holding::first_or_create` |
| 打勾寫成交價 | `update!(order { status: OrderStatus::Filled, .. })` |
| 三件事一起做完 | `db::transaction` |

## 原理

### 1. 撮合規則已經寫好了

第 5 天在純 Rust 寫過 `fill_price`：開盤價 ≤ 限價用開盤價成交，最低價 ≤ 限價用限價成交，鎖漲停、成交量不夠就不成交。今天的 `src/` 把它原封不動搬進 `Order` 模型：

```rust
    /// 第 5 天的撮合規則：用 `day` 的開盤、最高、最低價撮合，回傳成交價，不成交時回傳 `None`。
    pub fn fill_price(&self, day: &DailyPrice) -> Option<Decimal> {
        if self.quantity > day.volume {
            return None;
        }

        match self.side {
            Side::Buy if day.is_locked_up() => None,
            Side::Buy if day.open <= self.price => Some(day.open.clone()),
            Side::Buy if day.low <= self.price => Some(self.price.clone()),
            Side::Sell if day.is_locked_down() => None,
            Side::Sell if day.open >= self.price => Some(day.open.clone()),
            Side::Sell if day.high >= self.price => Some(self.price.clone()),
            _ => None,
        }
    }
```

跟第 5 天比，只差在 `Order` 和 `DailyPrice` 現在是 `#[model]`，欄位從 MySQL 讀出來。規則本身一行沒改，這就是第一週先把規則寫對的好處。

### 2. 把舊的股價當成新的一天：`--date`

委託的交易日是 2026-12-15（第 18 天下單時算出來的），但 `data/` 裡的練習股價是 12 月 1 日到 7 日的。今天的 `src/` 讓 `prices:import` 多一個 `--date`，把檔案裡的股價當成另一天：

```bash
cargo run --bin q1 -- prices:import --file ../data/practice-1.csv --date 2026-12-15
```

```rust
    let date = match date {
        Some(date) => date,
        None => parse_date(&first.date)?,
    };
```

這只是練習用。真的上線時，股價就是當天下載的那一份（第 26 天）。

### 3. 找出要撮合的委託

「交易日是這天或更早，而且還在等待中」：

```rust
let orders = Order::query()
    .filter(Order::pending() & Order::trade_date.le(date))
    .with(Order::stock)
    .order_by(Order::id)
    .get()
    .await?;
```

為什麼是「或更早」？假日沒有股價，交易日在假日的委託就會等到下一次有股價的那天（第 18 天說過，系統不知道國定假日）。

找那天的股價，可能找不到：

```rust
let day = DailyPrice::first_where(DailyPrice::stock_id.eq(order.stock_id) & DailyPrice::date.eq(date)).await?;
```

`first_where` 回傳 `Option<DailyPrice>`。這支股票那天沒有交易（像 `practice-3.csv` 的 1216，成交 0 股、沒有價格，匯入時就跳過了），就是 `None`。

### 4. 成交：三件事放在一個 transaction

跟第 20 天的取消一樣，先鎖使用者、再重讀委託：

```rust
db::transaction(async |_| {
    let mut user = User::lock(order.user_id).await?;

    // 拿到鎖以後再讀一次：等鎖的時候，這筆委託可能已經被取消了。
    let order = Order::query()
        .filter(Order::id.eq(order.id) & Order::pending())
        .first()
        .await?;
```

第 20 天的取消也是先鎖同一個使用者、再重讀。兩邊都這樣做，一筆委託就不會又取消又成交；撮合同時跑兩次，也不會成交兩次。

成交價用來算真正的成交金額和手續費：

```rust
let charges = stock.charges(Side::Buy, &price, order.quantity);
```

第一件事：持股加上去。

```rust
let mut holding = Holding::first_or_create(
    Holding::user_id.eq(user.id) & Holding::stock_id.eq(stock.id),
    create!(Holding {
        quantity: 0,
        cost: 0,
        ..
    }),
)
.await?;

update!(holding { quantity += order.quantity, cost += charges.cost() }).await?;
```

`first_or_create` 先用第一個參數的條件找；找不到就新增一列，條件裡用 `eq` 和 `&` 寫的欄位（`user_id`、`stock_id`）會自動抄過去，再加上 `create!` 裡的欄位。`create!` 最後的 `..` 告訴編譯器「其他必填欄位由條件提供」。

第二件事：退回多保留的錢。下單時用**限價**算的金額保留現金（第 18 天），成交價可能比較低：

```rust
let refund = order.reserved - charges.cost();
user.add_cash(refund).await?;
```

第三件事：委託改成成交，記下成交價和費用。

```rust
update!(order {
    status: OrderStatus::Filled,
    reserved: 0,
    filled_price: price.clone(),
    amount: charges.amount,
    fee: charges.fee,
    tax: charges.tax,
    settled_on: date,
})
.await?;
```

三件事任何一件失敗，`db::transaction` 會把前面做的都還原。「常見錯誤」裡有一個真的失敗的例子。

### 5. 今天先不處理的

- **賣出委託**：要扣持股、算證交稅，明天做。今天的 `orders:settle` 只查 `Order::side.eq(Side::Buy)`。
- **沒成交的委託**：委託是當日有效，沒成交應該失效、退錢。今天先讓它留在「等待中」，明天一起做。

## 對照 trade-system

`src/actions/orders.rs` 的 `fill`，買進的部分跟題 2 一樣：

```rust
pub async fn fill(mut user: User, mut order: Order, price: Decimal, date: Date) -> laravel::Result<Order> {
    let stock = Stock::find_or_fail(order.stock_id).await?;
    let charges = stock.charges(order.side, &price, order.quantity);
    let held = Holding::user_id.eq(user.id) & Holding::stock_id.eq(stock.id);

    match order.side {
        Side::Buy => {
            let mut holding = Holding::first_or_create(
                held,
                create!(Holding {
                    quantity: 0,
                    cost: 0,
                    ..
                }),
            )
            .await?;

            update!(holding { quantity += order.quantity, cost += charges.cost() }).await?;
            user.add_cash(stock.market, order.reserved - charges.cost()).await?;
        }
```

`add_cash` 多一個 `stock.market`，因為 trade-system 的台幣和美元現金分開記。`Side::Sell` 那一段是明天的內容。

trade-system 沒有 `--date`：它真的每天下載證交所的檔案，日期就是檔案裡的日期。

## 常見錯誤

### 第二次買同一支股票，用 `create!` 新增持股

我把題 2 的 `first_or_create` 換成直接 `create!(Holding { user_id, stock_id, quantity, cost }).await?` 試了一次。小明已經有 2301，再下一筆 2301 的零股，撮合時出錯：

```text
Duplicate entry '1-1' for key 'holdings.holdings_user_id_stock_id_unique' (Connection: mysql, Driver: MySQL, SQL: insert into `holdings` (`user_id`, `stock_id`, `quantity`, `cost`, `created_at`, `updated_at`) values (?, ?, ?, ?, ?, ?))
```

`holdings` 有 `user_id` + `stock_id` 的唯一索引（第 18 天的 migration），一個人一支股票只有一列。

錯誤發生在 transaction 裡，所以那筆委託還是「等待中」，現金也沒變，不會只做一半。

### 匯入時忘了 `--date`

`practice-1.csv` 沒加 `--date` 就會存成 2026-12-01。撮合 2026-12-15 時找不到那天的股價，每一筆都是：

```text
委託 #1：沒有成交，還在等待中
委託 #3：沒有成交，還在等待中
委託 #4：沒有成交，還在等待中
處理了 3 筆買進委託
```

用題 1 的 `orders:check` 會看得更清楚：每一筆都是「那天沒有股價」。

### 忘了退錢

不會有錯誤訊息。小明的委託 #1 保留了 986,403 元，實際只花 985,402 元，忘了退的話，他的現金會少 1,001 元，而且再也拿不回來（`reserved` 也被改成 0 了）。

## 題目

先用網站下兩筆委託（交易日都是 2026-12-15）：

- 小明：2603 限價 48 買 100 股。
- 小美：2301 限價 980 買 1,000 股。

加上小明在第 18 天下的 2301，一共三筆等待中的買進委託。

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1 -- orders:check --date 2026-12-15` | `cargo run --example q1 -- orders:check --date 2026-12-15` |
| 題 2 | `cargo run --bin q2 -- orders:settle --date 2026-12-15` | `cargo run --example q2 -- orders:settle --date 2026-12-15` |

### 題 1：哪些委託會成交

還沒匯入 12-15 的股價時：

```text
#1 2301 買進 限價 985.00 × 1,000 股：那天沒有股價
#3 2603 買進 限價 48.00 × 100 股：那天沒有股價
#4 2301 買進 限價 980.00 × 1,000 股：那天沒有股價
交易日到 2026-12-15 為止、還在等待中的委託有 3 筆
```

`prices:import --file ../data/practice-1.csv --date 2026-12-15` 以後：

```text
#1 2301 買進 限價 985.00 × 1,000 股：會成交，成交價 984.00
#3 2603 買進 限價 48.00 × 100 股：不會成交（開 48.75 高 50.20 低 48.50）
#4 2301 買進 限價 980.00 × 1,000 股：會成交，成交價 980.00
交易日到 2026-12-15 為止、還在等待中的委託有 3 筆
```

- #1：開盤 984 ≤ 985，用開盤價。
- #3：最低 48.50 還比 48 貴，買不到。
- #4：開盤 984 > 980，但最低 975 ≤ 980，用限價。

### 題 2：撮合買進委託

```text
委託 #1：2301 用 984.00 買進 1,000 股，花了 985,402 元，退回 1,001 元
委託 #3：沒有成交，還在等待中
委託 #4：2301 用 980.00 買進 1,000 股，花了 981,396 元，退回 0 元
處理了 3 筆買進委託
```

- 小明的現金：8,791 → 9,792 元（退回 1,001）。
- 小美的現金：18,604 元，沒變（限價成交，保留的剛好用完）。
- 「我的委託」頁上，#1 的狀態變成「成交 984.00」。
- 股票頁的「可以賣」變成 1,000 股。

```text
mysql> select user_id, stock_id, quantity, cost from holdings;
+---------+----------+----------+--------+
| user_id | stock_id | quantity | cost   |
+---------+----------+----------+--------+
|       1 |        1 |     1000 | 985402 |
|       2 |        1 |     1000 | 981396 |
+---------+----------+----------+--------+
```

再跑一次 `orders:settle`，只剩 #3 還在等待，已經成交的不會再撮合一次。

> 你的委託編號可能跟這裡不一樣，看你之前送出過幾筆。

## 小結

- 撮合規則第 5 天就寫好了，今天只是把它接上資料庫。
- 找委託：等待中、交易日是這天或更早。
- 成交的三件事（持股、退錢、委託）放在同一個 transaction，先鎖使用者、再重讀委託。
- 「沒有就建一列」用 `first_or_create`，唯一索引保證一個人一支股票只有一列。

## 延伸閱讀

- Laravel for Rust 文件：`docs/models.md`（Finding or creating models）、`docs/database.md`（Transactions）、`docs/console.md`
