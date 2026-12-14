# Day 8｜async：等待的時候做別的事

[← Day 7](../day07/README.md)｜[課程總覽](../README.md)｜[Day 9 →](../day09/README.md)

> 第二週：把規則搬進 Laravel　·　預計 1 小時

## 今天的目標

- 知道 `async fn`、`.await`、future 是什麼，以及為什麼網站要用它們。
- 用 `#[tokio::main]` 啟動 tokio，用 `tokio::join!` 同時等好幾件事。
- 用 `JoinSet` 和 `async move` 把工作丟到背景跑，再把結果收回來。

## 生活小故事：早餐店

阿傑在早餐店幫忙。一開始他很老實：煎一份蛋餅，站在鐵板前等它熟，裝好袋、交給客人，才接下一張單。早上七點的隊伍排到門外。

老闆看不下去：「蛋餅下鍋就去烤吐司，吐司進烤箱就去泡奶茶，哪個好了就先處理哪個。」同一個阿傑、同一台鐵板，一個早上能接的單多了好幾倍。他並沒有變快，只是**等的時候不再發呆**。

網站也是這樣。一個請求大部分時間都在等：等資料庫回答、等證交所的檔案下載完。Rust 的 async 讓伺服器在等一個請求的時候，先去處理別的請求。

| 故事裡 | Rust 裡 |
| --- | --- |
| 一張點單 | 一個 future（`async fn` 回傳的東西） |
| 開始做、等到好 | `.await` |
| 老闆排班，決定現在做哪張單 | tokio（async runtime） |
| 三樣東西一起做 | `tokio::join!(a, b, c)` |
| 交給另一個店員做，好了再拿回來 | `JoinSet::spawn`、`join_next` |

## 原理

### 1. `async fn` 和 `.await`

```rust
async fn download(name: &str, seconds: u64) -> String {
    tokio::time::sleep(Duration::from_secs(seconds)).await;
    name.to_owned()
}
```

呼叫 `download("股價", 2)` **不會**開始下載，只會得到一個 future，意思是「一件還沒做的工作」。要 `.await` 它，工作才會開始，並且等到做完拿到 `String`。

`.await` 只能寫在 `async fn` 或 `async { }` 區塊裡。在等待的時候，這個工作會把位子讓出來，tokio 可以先去跑別的工作。

### 2. tokio：決定現在跑哪個工作

Rust 本身只定義了 future，沒有附「排班的老闆」。最常用的 runtime 是 tokio，Laravel for Rust 也是建在 tokio 上。`#[tokio::main]` 會建立 runtime，然後把 `async fn main` 交給它跑：

```rust
#[tokio::main]
async fn main() {
    // 這裡可以 .await
}
```

明天開始，`app::configure().run()` 會幫我們啟動 tokio，所以之後的課程不會再看到 `#[tokio::main]`。但 handler、資料庫查詢、下載檔案全部都是 `async fn`，所以 `.await` 會到處出現。

`tokio::time::sleep` 是 async 版的等待，等的時候會讓出位子。`std::thread::sleep` 則會讓整個執行緒停下來，在 async 程式裡要避免。

### 3. `tokio::join!`：同時等好幾個

```rust
let (prices, names, dividends) = tokio::join!(
    download("股價", 2),
    download("公司名稱", 1),
    download("除權息", 1),
);
```

三個工作一起開始，全部做完才繼續。總時間是最久的那一個（2 秒），而不是加起來（4 秒）。

### 4. `JoinSet` 和 `async move`

數量不固定時（例如每個檔案一個工作），用 `JoinSet`。`spawn` 把工作交給 tokio，馬上回來；`join_next().await` 等下一個做完的工作，全部收完會回傳 `None`：

```rust
let mut tasks = JoinSet::new();

for number in [1, 2, 3] {
    let name = format!("practice-{number}.csv");
    tasks.spawn(async move { count_rows(name).await });
}

while let Some(finished) = tasks.join_next().await {
    // finished 是 Result：工作 panic 的話是 Err
}
```

被 `spawn` 的工作可能比建立它的函式活得更久，所以它不能借用外面的變數。`async move` 會把用到的變數（這裡是 `name`）搬進工作裡，就跟第一門課 closure 的 `move` 一樣。

工作完成的順序不一定，所以題 2 收完之後再排序。

## 對照 trade-system

trade-system 的 `src/main.rs` 沒有 `#[tokio::main]`：

```rust
fn main() -> ExitCode {
    app::configure().run()
}
```

`run()` 自己建立 tokio runtime，再依照命令列參數決定要啟動網站（`serve`）、執行資料庫遷移（`migrate`），還是跑我們自己寫的指令。

真正用到 async 的地方到處都是。例如下載證交所的股價（`src/actions/prices.rs`，第 26 天會寫）：

```rust
pub async fn import() -> laravel::Result<Date> {
    let response = client::get(SOURCE)
        .timeout(30.seconds())
        .retry(3, 1.seconds())
        .ensure_successful()
        .await?;
```

這裡的 `.await?` 是兩件事：`.await` 等下載完成，`?` 在失敗時把錯誤往上傳。

## 常見錯誤

### 忘了 `.await`

```rust
let file: String = download("股價");
```

```text
error[E0308]: mismatched types
 --> src/main.rs:7:24
  |
7 |     let file: String = download("股價");
  |               ------   ^^^^^^^^^^^^^^^^ expected `String`, found future
  |               |
  |               expected due to this
  |
note: calling an async function returns a future
 --> src/main.rs:7:24
  |
7 |     let file: String = download("股價");
  |                        ^^^^^^^^^^^^^^^^
help: consider `await`ing on the `Future`
  |
7 |     let file: String = download("股價").await;
  |                                        ++++++
```

如果沒有寫型別，例如 `download("股價");` 單獨一行，就不會有錯誤，只有一個「future 沒被使用」的警告，而工作根本沒做。看到 `unused implementer of Future` 的警告，幾乎都是忘了 `.await`。

### spawn 的工作借用了外面的變數

```rust
tasks.spawn(async { count_rows(&name).await });
```

```text
error[E0373]: async block may outlive the current function, but it borrows `name`, which is owned by the current function
  --> src/main.rs:13:21
   |
13 |         tasks.spawn(async { count_rows(&name).await });
   |                     ^^^^^               ---- `name` is borrowed here
   |                     |
   |                     may outlive borrowed value `name`
   |
   = note: async blocks are not executed immediately and must either take a reference or ownership of outside variables they use
help: to force the async block to take ownership of `name` (and any other referenced variables), use the `move` keyword
   |
13 |         tasks.spawn(async move { count_rows(&name).await });
   |                           ++++
```

照建議加上 `move`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |

### 題 1：一個接一個，還是一起來

寫 `one_by_one` 和 `all_at_once`。

參考解答的輸出：

```text
一個接一個：
  開始下載 股價
  股價 下載完了
  開始下載 公司名稱
  公司名稱 下載完了
  開始下載 除權息
  除權息 下載完了
拿到 ["股價", "公司名稱", "除權息"]，花了 4.0 秒
一起下載：
  開始下載 股價
  開始下載 公司名稱
  開始下載 除權息
  公司名稱 下載完了
  除權息 下載完了
  股價 下載完了
拿到 ["股價", "公司名稱", "除權息"]，花了 2.0 秒
```

「公司名稱」和「除權息」都是 1 秒，誰先印出來不一定。

### 題 2：同時讀五份檔案

在 `main` 裡 spawn 六個讀檔的工作，收回結果、排序、印出。

參考解答的輸出（錯誤訊息會依作業系統不同）：

```text
practice-1.csv：10 支股票
practice-2.csv：10 支股票
practice-3.csv：10 支股票
practice-4.csv：10 支股票
practice-5.csv：10 支股票
practice-9.csv：讀不到（No such file or directory (os error 2)）
```

## 小結

- `async fn` 回傳 future，`.await` 才會真的去做；等待時會讓出位子給別的工作。
- tokio 是排班的老闆。明天起由 Laravel 啟動它。
- `tokio::join!` 同時等固定的幾件事；`JoinSet` 處理數量不固定的工作，`async move` 把變數搬進去。

## 延伸閱讀

- [Tokio 教學（英文）](https://tokio.rs/tokio/tutorial)
- [Asynchronous Programming in Rust（英文）](https://rust-lang.github.io/async-book/)
