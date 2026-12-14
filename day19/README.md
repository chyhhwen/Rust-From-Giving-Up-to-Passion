# Day 19｜同時送出的兩筆委託：transaction 和鎖

[← Day 18](../day18/README.md)｜[課程總覽](../README.md)｜[Day 20 →](../day20/README.md)

> 第三週：會員和下單　·　預計 1 小時

## 今天的目標

- 親眼看到兩個同時進來的請求，花掉同一筆錢。
- 用 `db::transaction` 讓「扣錢」和「存委託」一起成功或一起失敗。
- 用 `lock_for_update` 鎖住使用者，讓第二個請求排隊。

## 生活小故事：兩個櫃台、同一本存摺

小明和小美共用一個帳戶，裡面有 12,794 元。兩個人同時走進同一家銀行，分別在一號、二號櫃台各領 10,000 元。

兩個行員同時查帳：「有 12,794 元，夠。」兩個人都去數鈔票，數完再把帳本扣掉 10,000 元。結果兩個人都拿到錢，帳戶變成 -7,206 元。

銀行的做法是：一號櫃台查帳的時候，先把帳本「借走」。二號櫃台要查同一個帳戶，只能等一號還回來。等到了，二號看到的是 2,794 元，就說：「不夠喔。」

| 故事裡 | Laravel 裡 |
| --- | --- |
| 兩個櫃台同時辦 | 兩個同時進來的請求 |
| 查帳、數鈔票、扣帳 | `check`、算費用、`add_cash` |
| 把帳本借走 | `lock_for_update()` |
| 辦完才還帳本 | transaction 結束 |
| 數到一半停電，帳也不能扣 | transaction 失敗就 rollback |

## 原理

### 1. 先看它壞掉

題 1 的 `cash:race` 同時跑兩個 `reserve`，每個都是「讀使用者、看現金夠不夠、等一下、扣錢」：

```rust
async fn reserve(user_id: i64, amount: i64) -> laravel::Result<bool> {
    let mut user = User::find_or_fail(user_id).await?;

    if user.cash < amount {
        return Ok(false);
    }

    // 故意等一下，讓另一筆有機會插進來。真的網站裡，這段時間是在查資料、算費用。
    tokio::time::sleep(Duration::from_millis(500)).await;

    user.add_cash(-amount).await?;

    Ok(true)
}
```

```text
$ cargo run --bin q1 -- cash:race ming@example.com 10000
小明 有 12,794 元，同時保留兩筆 10,000 元：
第 1 筆：保留成功
第 2 筆：保留成功
現在剩 -7,206 元。
```

兩個都在對方扣錢以前讀到 12,794 元，所以都過了檢查。`add_cash` 是 `cash = cash + ?`，兩次都會扣到，最後變成負的。

那 0.5 秒是為了讓你每次都看得到。真的網站不用等那麼久：第 18 天的 `orders::store` 在「檢查」和「扣錢」中間也查了好幾次資料庫，我用 `race.sh` 同時送兩筆試了三次，有兩次變成負的。

### 2. 鎖住那一列

```rust
async fn lock(id: i64) -> laravel::Result<User> {
    User::query()
        .filter(User::id.eq(id))
        .lock_for_update()
        .first_or_fail()
        .await
}
```

`lock_for_update()` 讓 MySQL 送出 `SELECT ... FOR UPDATE`：讀出這一列，並鎖住它。別的請求也要 `FOR UPDATE` 讀同一列時，會停下來等，直到鎖被放開。

鎖什麼時候放開？transaction 結束的時候。所以要包在 `db::transaction` 裡：

```rust
async fn reserve(user_id: i64, amount: i64) -> laravel::Result<bool> {
    db::transaction(async |_| {
        let mut user = lock(user_id).await?;

        if user.cash < amount {
            return Ok(false);
        }

        tokio::time::sleep(Duration::from_millis(500)).await;

        user.add_cash(-amount).await?;

        Ok(true)
    })
    .await
}
```

```text
$ cargo run --bin q1 -- cash:race ming@example.com 10000
小明 有 12,794 元，同時保留兩筆 10,000 元：
第 1 筆：保留成功
第 2 筆：現金不足
現在剩 2,794 元。
```

第二筆在 `lock` 那一行等了 0.5 秒，等到的是扣過的 2,794 元。

### 3. 只有 transaction、或只有鎖，都不夠

- **有 transaction、沒有鎖**（`find_or_fail` 包在 `db::transaction` 裡）：兩筆還是都成功，剩 -7,206 元。MySQL 的 transaction 不會讓別人停下來等，兩邊都讀得到 12,794 元。
- **有鎖、沒有 transaction**（`lock` 但沒包 `db::transaction`）：一樣剩 -7,206 元。沒有 transaction 時，每一句 SQL 自己就是一個 transaction，`SELECT ... FOR UPDATE` 一做完就放開了。

這兩種都試過，結果都跟沒有保護一樣。這種錯不會編譯失敗，平常也測不出來，要同時來才會出事。

### 4. transaction 的另一個用處：一起成功、一起失敗

`orders::store` 做兩件事：扣現金、存委託。如果扣完錢，存委託時失敗了（資料庫斷線、欄位太長），錢就不見了。`db::transaction` 的閉包回傳 `Err`，裡面做過的事全部取消（rollback）；回傳 `Ok` 才一起寫進去（commit）。

```rust
let order = db::transaction(async |_| {
    let mut user = lock(user.id).await?;
    let charges = form.check(&user, &stock).await?;

    let reserved = match form.side {
        Side::Buy => charges.cost(),
        Side::Sell => 0,
    };

    user.add_cash(-reserved).await?;

    create!(Order {
        user: &user,
        reserved,
        trade_date: Order::next_trade_date()?,
        ..form
    })
    .await
})
.await?;
```

- 檢查（`check`）也要放在鎖的後面，不然檢查時看到的現金，跟扣錢時的不一樣。
- `check` 裡的 `invalid!` 也是一種 `Err`，會讓 transaction rollback，再變成表單上的錯誤訊息。
- 閉包裡 `lock(user.id)` 讀到的是新的 `User`，名字一樣叫 `user`，把外面的 `Authenticated<User>` 蓋掉，後面用的都是鎖住的這一個。

### 5. 讓兩個請求同時來：`race.sh`

在瀏覽器裡很難「同時」按兩個按鈕。今天的資料夾有一個 `race.sh`：登入、打開股票頁拿 CSRF token，再同時送兩筆一樣的委託，印出前後的現金。

```text
$ bash race.sh ming@example.com password123 6201 8.02 1000
送出前：現金 12,794 元
送出後：現金 -3,286 元
```

8.02 元 × 1,000 股加手續費是 8,040 元，一筆買得起、兩筆買不起。現金變成負的，就是兩筆都過了。登入的電子郵件和密碼用 `--data-urlencode` 放在 POST 的內容裡，不會出現在網址上。

## 對照 trade-system

trade-system 的 `src/models/user.rs` 有一模一樣的 `lock`：

```rust
    /// Loads a user and holds their row until the transaction ends. Everything that changes an account's cash, orders,
    /// or holdings takes this lock first, so two changes can't spend the same cash or shares.
    pub async fn lock(id: i64) -> laravel::Result<User> {
        User::query()
            .filter(User::id.eq(id))
            .lock_for_update()
            .first_or_fail()
            .await
    }
```

註解說「每個會動到現金、委託或持股的地方，都先拿這個鎖」。之後的取消委託（第 20 天）、撮合（第 22、23 天）也都會先 `User::lock`。大家都先鎖使用者，就不用記「這裡要鎖哪幾列」，也不會互相卡住。

`orders.rs` 的 `store` 也是 `db::transaction` 加 `User::lock`，跟題 2 一樣（第 18 天的「對照」貼過）。

## 常見錯誤

這一天的錯誤都不會編譯失敗，只會在同時有兩個請求時算錯錢。

| 寫法 | `cash:race … 10000` 的結果 |
| --- | --- |
| 沒有 transaction、沒有鎖 | 兩筆都成功，剩 -7,206 元 |
| 有 transaction、沒有鎖 | 兩筆都成功，剩 -7,206 元 |
| 有鎖、沒有 transaction | 兩筆都成功，剩 -7,206 元 |
| transaction 裡先 `lock` 再檢查 | 一筆成功、一筆現金不足，剩 2,794 元 |

還有一種：鎖了，可是檢查放在鎖的前面（先 `check(&user)` 再 `lock`）。檢查用的是沒鎖之前讀到的現金，兩筆還是可能都過。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1 -- cash:race ming@example.com 10000` | `cargo run --example q1 -- cash:race ming@example.com 10000` |
| 題 2 | `cargo run --bin q2`，另一個終端機 `bash race.sh …` | `cargo run --example q2` |

金額要選「一筆夠、兩筆不夠」的。先到 <http://127.0.0.1:8000/account> 看看自己有多少現金。`race.sh` 要用 bash 跑，Windows 請用 Git Bash。

### 題 1：兩筆同時來，錢會不會被花兩次

參考解答（小明在第 18 天下過兩筆委託，現金剩 12,794 元）：

```text
$ cargo run --example q1 -- cash:race ming@example.com 10000
小明 有 12,794 元，同時保留兩筆 10,000 元：
第 1 筆：保留成功
第 2 筆：現金不足
現在剩 2,794 元。
```

`cash:race` 最後會把保留的錢加回去，跑幾次都不會真的花掉。

### 題 2：下單也要鎖

參考解答：

```text
$ bash race.sh ming@example.com password123 6201 8.02 1000
送出前：現金 12,794 元
送出後：現金 4,754 元
```

只扣了一次 8,040 元。`orders` 表只多一筆，另一筆被 `check` 擋下來（「現金不足」）。多出來的這一筆委託是真的存起來了，之後幾天會用到。

## 小結

- 「先讀、再檢查、再寫」的程式，兩個請求同時來就可能都過關。
- `lock_for_update()` 鎖住讀到的列，別人要等；鎖到 transaction 結束才放開。
- `db::transaction`：回傳 `Ok` 才 commit，`Err`（包括 `invalid!`）就 rollback。
- 鎖和 transaction 缺一不可，而且檢查要放在鎖的後面。
- 會動到錢的地方，都先鎖同一個東西（使用者）。

## 延伸閱讀

- Laravel for Rust 文件：`docs/database.md`（Transactions）、`docs/queries.md`（Pessimistic locking）、`docs/tasks.md`（`task::spawn`）
