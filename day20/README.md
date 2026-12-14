# Day 20｜我的委託：列表、取消，和誰可以取消

[← Day 19](../day19/README.md)｜[課程總覽](../README.md)｜[Day 21 →](../day21/README.md)

> 第三週：會員和下單　·　預計 1 小時

## 今天的目標

- 做一個只列出自己委託的頁面。
- 用 `DELETE` 取消委託，退回保留的現金；開盤以後就不能取消。
- 用 policy 決定誰可以取消哪一筆，別人的委託回 404。

## 生活小故事：取消訂位

小美打電話給餐廳：「我要取消明天的訂位。」店員先問：「請問訂位人的大名和電話？」確定是小美本人的訂位，才把訂金退回去。

如果阿傑打電話來說要取消小美的訂位，店員只會說：「查不到這筆訂位喔。」不會說「這是別人的，你不能取消」，因為那等於告訴阿傑「小美明天有來吃飯」。

晚上六點開始用餐以後才打來取消，店員就說：「已經開始了，不能取消。」

| 故事裡 | Laravel 裡 |
| --- | --- |
| 查自己的訂位 | `user.orders()` |
| 確定是本人 | `user.authorize(OrderPolicy::delete, &order)` |
| 「查不到這筆訂位」 | `Access::deny_as_not_found()`，回 404 |
| 已經開始用餐 | `has_opened()`：交易日開盤了 |
| 退訂金 | `user.add_cash(order.reserved)` |

## 原理

### 1. 只查自己的：從關聯開始

```rust
pub async fn index(user: Authenticated<User>) -> laravel::Result<View> {
    let orders = user
        .orders()
        .with(Order::stock)
        .order_by(Order::id.desc())
        .paginate(20)
        .await?;
```

`user.orders()` 是第 18 天加的 `#[has_many]` 關聯，查詢會自動加上 `where user_id = ?`。寫成 `Order::query()` 也查得出東西，只是會查到所有人的委託。

模板要顯示股票代號和名稱，所以 `.with(Order::stock)` 一起載入（第 14 天學過，少了它會 panic）。

這個頁面今天還沒放進上方的選單。先直接打開 <http://127.0.0.1:8000/orders>，明天的 `src/` 會加上「委託」的連結。

### 2. 用 DELETE 取消

```rust
route.delete("/orders/{order}", orders::destroy);
```

HTML 表單只能送 GET 和 POST。模板裡的取消按鈕送 POST，再多一個藏起來的 `_method`，Laravel 就當它是 DELETE：

```html
<form class="inline" method="POST" action="{{ route("orders::destroy", order) }}">
    {{ csrf_field() }}
    <input type="hidden" name="_method" value="DELETE">
    <button type="submit">取消</button>
</form>
```

網址上的 `{order}` 會用 id 找出那筆 `Order`，交給 handler 的 `order: Order` 參數。找不到就是 404。委託沒有像股票一樣設 `route_key`，所以模板的 `route("orders::destroy", order)` 直接用 id 就對了。

### 3. Policy：誰可以做什麼

```rust
pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn delete(user: &User, order: &Order) -> Access {
        if user.id == order.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
```

handler 的第一行：

```rust
user.authorize(OrderPolicy::delete, &order).await?;
```

不是自己的委託，`authorize` 回傳錯誤，`?` 把它變成回應。`deny_as_not_found()` 回的是 404，跟「沒有這筆委託」一模一樣，別人猜不出 1 號委託存不存在。用 `Access::deny("…")` 的話是 403，等於告訴對方「有這筆，只是不是你的」。

規則寫在 policy 裡，不寫在 handler 裡：之後要加「管理員也可以取消」，只要改一個地方。

### 4. 取消：鎖、重讀、退錢

```rust
async fn cancel(order: &Order) -> laravel::Result<bool> {
    db::transaction(async |_| {
        let mut user = User::lock(order.user_id).await?;

        // 拿到鎖以後再讀一次：等鎖的時候，這筆委託可能已經被取消了。
        let order = Order::query()
            .filter(Order::id.eq(order.id) & Order::pending())
            .first()
            .await?;

        let Some(mut order) = order else {
            return Ok(false);
        };

        if has_opened(&order)? {
            return Ok(false);
        }

        user.add_cash(order.reserved).await?;

        update!(order {
            status: OrderStatus::Cancelled,
            reserved: 0,
        })
        .await?;

        Ok(true)
    })
    .await
}
```

- 跟昨天一樣先 `User::lock`。這次鎖的是委託的主人（`order.user_id`），不是按按鈕的人，雖然 policy 已經保證他們是同一個人。
- 網址帶來的 `order` 是鎖之前讀的。同時按兩次取消，兩個請求都拿到「等待中」的委託；第二個等到鎖以後重讀，就讀不到等待中的了，不會退兩次錢。
- `Order::pending()` 是第 18 天放在模型裡的條件，`&` 把兩個條件用 AND 接起來。

### 5. 開盤了就不能取消

```rust
fn has_opened(order: &Order) -> laravel::Result<bool> {
    Ok(laravel::now().timestamp() >= market::opening(order.trade_date)?)
}
```

`market::opening(date)` 是那天台北時間 9 點的那一刻。今天下午送出的委託，交易日是明天，明天 9 點以前都還能取消。

## 對照 trade-system

trade-system 的 `OrderPolicy` 跟題 2 一字不差（`src/models/order.rs`）：

```rust
#[policy]
impl OrderPolicy {
    pub fn delete(user: &User, order: &Order) -> Access {
        if user.id == order.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
```

取消寫在 `src/actions/orders.rs`，也是先鎖再重讀。它沒有另外寫 `has_opened`，而是把「交易日還沒到」直接寫進查詢條件：

```rust
    db::transaction(async |_| {
        let user = User::lock(order.user_id).await?;

        let order = Order::query()
            .filter(Order::id.eq(order.id) & Order::pending())
            .filter(Order::trade_date.ge(Order::next_trade_date(market)?))
            .first()
            .await?;
```

`destroy` 多分了幾種情況，告訴使用者為什麼不能取消：

```rust
    let toast = if !actions::orders::follow_one(&order).await? {
        "現在查不到即時行情，不知道這筆委託成交了沒有，請稍後再取消。"
    } else if actions::orders::cancel(&order).await? {
        "委託已取消。"
    } else if Order::find_or_fail(order.id).await?.status == OrderStatus::Filled {
        "這筆委託已經成交了。"
    } else {
        "這筆委託已經不能取消了。"
    };
```

## 常見錯誤

### 網址參數的名字跟參數型別對不起來

路由寫成 `/orders/{id}`，handler 卻收 `order: Order`。編譯會過，按下取消才出錯（500）：

```text
can't find a `app::models::order::Order`: the route has no `order` parameter; to find it by another parameter, call `request.model("...")`
```

`{order}` 的名字要跟模型對得上。

### 忘了 `authorize`

也會編譯過。我拿掉 `authorize` 試了一次：小美登入，送出 `DELETE /orders/1`，畫面顯示「委託已取消，保留的現金退回來了。」，小明的 986,403 元被退回小明的帳戶。錢沒有跑到小美那裡（`User::lock(order.user_id)` 鎖的是小明），但小明的委託被別人取消了。

### 只看 404 分不出來

`deny_as_not_found` 和找不到委託都是 404，這是故意的。自己測試的時候，記得也試試「自己的委託」能不能取消，不要只看到 404 就以為 policy 寫對了。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1`，登入後打開 <http://127.0.0.1:8000/orders> | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2`，登入後打開 <http://127.0.0.1:8000/orders> | `cargo run --example q2` |

### 題 1：我的委託

參考解答（小明在第 18 天下的兩筆）：

```text
委託
現在下單的話，交易日是 2026-12-15。
股票          買賣  限價    股數   交易日      狀態
6201 小確幸生技  買進  8.02    100    2026-12-15  等待中
2301 小島半導體  買進  985.00  1,000  2026-12-15  等待中
```

新註冊的小美打開同一頁，看到的是「還沒有委託。到 股票 挑一支下單吧。」

### 題 2：取消委託

參考解答：

| 做的事 | 結果 |
| --- | --- |
| 小明取消 6201 那筆 | 「委託已取消，保留的現金退回來了。」，狀態變成「已取消」，現金從 12,794 變成 13,597 元 |
| 再送一次同一筆的取消 | 「這筆委託已經不能取消了。」 |
| 把 2301 那筆的交易日改成今天（已經過了 9 點）再取消 | 「這筆委託已經不能取消了。」 |
| 小美送出 `DELETE /orders/1`（小明的） | 404 Not Found |
| 小美送出 `DELETE /orders/999`（沒有這筆） | 404 Not Found |
| 不帶 CSRF token | 419 |

「改交易日」是我在 MySQL 裡直接改的，測完再改回去：

```text
mysql> update orders set trade_date = '2026-12-14' where id = 1;
mysql> update orders set trade_date = '2026-12-15' where id = 1;
```

## 小結

- 從關聯開始查（`user.orders()`），才不會查到別人的資料。
- `_method=DELETE` 讓 HTML 表單也能送 DELETE。
- `{order}` 自動找出 `Order`；名字要對得上。
- Policy 集中寫「誰可以做什麼」，`deny_as_not_found` 不洩漏資料存不存在。
- 取消也要先鎖、再重讀，確定還是等待中才退錢。

## 延伸閱讀

- Laravel for Rust 文件：`docs/authorization.md`、`docs/routing.md`（Models in route parameters、Form method spoofing）、`docs/model-relationships.md`
