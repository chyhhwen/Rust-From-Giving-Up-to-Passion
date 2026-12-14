# Day 23｜收盤撮合：賣出成交和委託失效

[← Day 22](../day22/README.md)｜[課程總覽](../README.md)｜[Day 24 →](../day24/README.md)

> 第四週：結算、排程和測試　·　預計 1 小時

## 今天的目標

- 賣出成交：扣持股、按比例扣成本、拿回扣掉手續費和證交稅的錢。
- 沒成交的委託失效，退回保留的現金。
- 匯入股價以後自動撮合，一個指令做完收盤後的事。

## 生活小故事：寄賣

小明把五台二手腳踏車放在阿傑的店裡寄賣，當初一共花了 10,000 元買進。

- 賣掉兩台，每台 2,500。阿傑抽 100 元手續費，再替政府收 50 元的稅，交給小明 4,850。小明的帳本上，剩下三台的成本是 10,000 × 3 ÷ 5 = 6,000 元。
- 剩下的三台全部賣掉以後，帳本上那一行直接劃掉，不留一行「腳踏車 0 台、成本 0」。
- 小美請阿傑代買一台腳踏車，預付了 3,000。今天市集沒有便宜的，委託到期作廢，3,000 退還給小美。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 拿回的 4,850 | `charges.proceeds()`：成交金額 − 手續費 − 證交稅 |
| 剩下三台的成本 | `holding.cost * order.quantity / holding.quantity` 扣掉以後 |
| 劃掉那一行 | `holding.delete()` |
| 委託作廢、退預付 | `close(.., OrderStatus::Expired, ..)` |

## 原理

### 1. 賣出委託沒有保留現金

第 18 天下單時，買進委託先扣一筆 `reserved`；賣出委託的 `reserved` 是 0，它占用的是**股數**。股票頁的「可以賣」是持股減掉還在等待中的賣出委託（`User::sellable`）。我替小明下了兩筆各 500 股的賣單以後，再賣 1 股就被擋下來：

```text
現金 9,792 元，可以賣 0 股。
可以賣的股數不足。
```

所以撮合賣出時，持股一定夠，用 `first_or_fail` 找就好。

### 2. 賣出成交

```rust
Side::Sell => {
    let mut holding = Holding::query().filter(held).first_or_fail().await?;

    if holding.quantity == order.quantity {
        holding.delete().await?;
    } else {
        let cost = holding.cost * order.quantity / holding.quantity;

        update!(holding { quantity -= order.quantity, cost -= cost }).await?;
    }

    user.add_cash(charges.proceeds()).await?;
}
```

- **成本按比例扣**：小明 1,000 股的成本是 985,402 元，賣掉 500 股，扣掉 985,402 × 500 ÷ 1,000 = 492,701，剩 492,701。損益（第 24 天）就是拿市值跟這個成本比。
- **先乘再除**：寫成 `holding.cost / holding.quantity * order.quantity`，整數除法先把 985,402 ÷ 1,000 變成 985，乘回來只有 492,500，差了 201 元。
- **全部賣掉就刪掉**：不刪的話會留下一列 0 股、成本 0 的持股（「常見錯誤」有實際的例子）。
- **拿回的錢**：`proceeds()` 是第 3 天寫的，成交金額減手續費、減證交稅（一般股票千分之三）。

### 3. 沒成交就失效

迷你交易系統的委託是「當日有效」：拿交易日的股價撮合一次，沒成交就結束。昨天先讓它們留在等待中，今天補上：

```rust
match day.and_then(|day| order.fill_price(&day)) {
    Some(price) => fill(user, order, price, date).await,
    None => close(user, order, OrderStatus::Expired, date).await,
}
```

`day` 是 `None`（股價檔裡沒有這支股票，像停牌或那天沒成交）也一起失效。

```rust
async fn close(mut user: User, mut order: Order, status: OrderStatus, date: Date) -> laravel::Result<String> {
    user.add_cash(order.reserved).await?;

    let refund = order.reserved;

    update!(order {
        status,
        reserved: 0,
        settled_on: date,
    })
    .await?;
```

賣出委託的 `reserved` 是 0，`add_cash(0)` 不會改變什麼，不用另外判斷。它占用的股數，在委託不是「等待中」以後就自然放出來了，因為 `sellable` 只算等待中的賣單。

`close` 多收一個 `status`，是因為第 20 天的取消做的事幾乎一樣（退錢、改狀態）。明天的 `src/` 會讓取消也用它。

### 4. 匯入股價就撮合

收盤後要做的事只有一件：股價進來，撮合。分成兩個指令，總有一天會忘了跑第二個。題 2 讓 `prices:import` 匯入完直接撮合：

```rust
    let date = prices::import(&csv, date).await?;
    console.success(format!("已匯入 {date} 的股價"));

    // 股價進來了，馬上撮合，不用再記得跑另一個指令。
    settle(date, console).await
```

在 `src/bin/` 寫一個同名的 `#[command("prices:import")]`，會蓋掉 `src/` 裡那一個。（`orders:settle` 也是這樣蓋掉的。）

## 對照 trade-system

`src/actions/orders.rs` 的 `settle` 跟題 2 一樣，多了一個「只撮合這個市場的股票」：

```rust
pub async fn settle(market: Market, date: Date) -> laravel::Result<usize> {
    let orders = Order::query()
        .filter(Order::pending() & Order::trade_date.le(date))
        .has_where(Order::stock, Stock::market.eq(market))
        .order_by(Order::id)
        .get()
        .await?;
```

`close` 也一樣，只是現金分台幣和美元：

```rust
async fn close(
    mut user: User,
    mut order: Order,
    market: Market,
    status: OrderStatus,
    settled_on: Option<Date>,
) -> laravel::Result<()> {
    user.add_cash(market, order.reserved).await?;
    update!(order {
        status,
        reserved: 0,
        settled_on
    })
    .await?;
```

`settled_on` 是 `Option<Date>`：取消的委託沒有「用哪天的股價」，存 `NULL`。

賣出的那一段跟題 1 一字不差：

```rust
        Side::Sell => {
            let mut holding = Holding::query().filter(held).first_or_fail().await?;

            if holding.quantity == order.quantity {
                holding.delete().await?;
            } else {
                let cost = holding.cost * order.quantity / holding.quantity;

                update!(holding { quantity -= order.quantity, cost -= cost }).await?;
            }

            user.add_cash(stock.market, charges.proceeds()).await?;
        }
```

`prices:import`（`src/console/import_prices.rs`）匯入後也是馬上撮合：

```rust
    let date = prices::import().await?;
    let settled = orders::follow_session(date).await? + orders::settle(Market::Tw, date).await?;
```

`follow_session` 用即時行情處理盤中的委託，不在這門課的範圍。

## 常見錯誤

### 全部賣掉卻沒刪持股

我把題 1 的 `if holding.quantity == order.quantity` 拿掉、一律用 `update!` 扣。小美 1,000 股全部賣掉以後：

```text
mysql> select user_id, stock_id, quantity, cost from holdings;
+---------+----------+----------+--------+
| user_id | stock_id | quantity | cost   |
+---------+----------+----------+--------+
|       1 |        1 |      500 | 492701 |
|       2 |        1 |        0 |      0 |
+---------+----------+----------+--------+
```

沒有錯誤訊息，但小美的資產頁會多一支「0 股」的股票。

### 先除再乘

見「原理 2」：985,402 / 1,000 * 500 只有 492,500，剩下的成本多了 201 元，這 201 元會一直留在帳上，直到全部賣掉。

### 忘了蓋掉 `prices:import`

題 2 只寫了 `settle`，沒寫 `prices:import` 的話，跑的是 `src/` 裡的版本，只匯入、不撮合。看輸出有沒有「委託 #…」那幾行就知道。

## 題目

接著第 22 天的資料：小明有 1,000 股 2301，小美也有 1,000 股，小明還有一筆沒成交的 2603 買單（#3）。先用網站下三筆賣單：

- 小明：2301 限價 990 賣 500 股（#5）。
- 小明：2301 限價 1010 賣 500 股（#6）。
- 小美：2301 限價 1000 賣 1,000 股（#7）。

練習用 `practice-2.csv` 當成 2026-12-16 的股價。三筆賣單的交易日是 2026-12-15，「交易日是這天或更早」的都會一起撮合。

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1 -- prices:import --file ../data/practice-2.csv --date 2026-12-16`，再 `cargo run --bin q1 -- orders:settle --date 2026-12-16` | `cargo run --example q1 -- orders:settle --date 2026-12-16` |
| 題 2 | `cargo run --bin q2 -- prices:import --file ../data/practice-2.csv --date 2026-12-16` | `cargo run --example q2 -- prices:import --file ../data/practice-2.csv --date 2026-12-16` |

### 題 1：賣出成交

```text
委託 #3：沒有成交，還在等待中
委託 #5：2301 用 998.00 賣出 500 股，手續費 711、證交稅 1,497，拿回 496,792 元
委託 #6：沒有成交，還在等待中
委託 #7：2301 用 1000.00 賣出 1,000 股，手續費 1,425、證交稅 3,000，拿回 995,575 元
用 2026-12-16 的股價處理了 4 筆委託
```

- #5：開盤 998 ≥ 990，用開盤價。
- #6：最高只到 1005，沒到 1010。
- #7：開盤 998 < 1000，但最高 1005 ≥ 1000，用限價。
- #3：2603 那天鎖漲停（開高低收都是 54.6），買不到。

小明的現金 9,792 → 506,584 元，持股剩 500 股、成本 492,701；小美的現金 18,604 → 1,014,179 元，持股那一列刪掉了。

### 題 2：失效和自動撮合

從題 1 之前的資料開始跑（只跑一次 `prices:import`）：

```text
已匯入 2026-12-16 的股價
委託 #3：沒有成交，失效，退回 4,806 元
委託 #5：2301 用 998.00 賣出 500 股，手續費 711、證交稅 1,497，拿回 496,792 元
委託 #6：沒有成交，失效
委託 #7：2301 用 1000.00 賣出 1,000 股，手續費 1,425、證交稅 3,000，拿回 995,575 元
用 2026-12-16 的股價處理了 4 筆委託
```

如果已經跑過題 1，題 2 只會處理還在等待中的 #3 和 #6。

小明的現金變成 511,390 元（多了退回的 4,806）。再匯入一次同一個檔案：

```text
已匯入 2026-12-16 的股價
用 2026-12-16 的股價處理了 0 筆委託
```

> 委託編號、日期看你自己的資料庫。下單時頁面上寫的交易日，就是你要撮合的那天或更早。

## 小結

- 賣出成交：持股按比例扣成本（先乘再除），全部賣掉就刪掉，現金加上 `proceeds()`。
- 委託當日有效：沒成交、沒股價都失效，退回保留的現金。
- 匯入股價就撮合，收盤後只要跑一個指令。
- `src/bin/` 裡的同名指令會蓋掉 `src/` 的。

## 延伸閱讀

- Laravel for Rust 文件：`docs/models.md`（Deleting models）、`docs/console.md`、`docs/database.md`（Transactions）
