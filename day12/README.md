# Day 12｜MySQL、遷移和第一個指令

[← Day 11](../day11/README.md)｜[課程總覽](../README.md)｜[Day 13 →](../day13/README.md)

> 第二週：把規則搬進 Laravel　·　預計 1 小時

## 今天的目標

- 讓 Laravel 連上 MySQL，知道帳號密碼寫在哪裡。
- 看懂遷移（migration）：用 Rust 寫「資料表長什麼樣子」，用 `migrate` 建出來。
- 用 `#[command]` 寫自己的命令列指令，用 `db::table` 新增和查詢資料。

## 生活小故事：圖書館的書架

阿傑在社區圖書館當志工。新館開幕前，館長給他一張「書架設計圖」：每一層放什麼、標籤怎麼貼、書號不能重複。工人照著圖把書架釘好，之後要加一層，館長就再畫一張「加一層」的圖，工人照做，並且在登記簿上記下「這張圖做過了」。

書架釘好以後，阿傑每天的工作是上架和查書。他有兩個小工具：一本「上架登記表」和一台「查詢機」。

| 故事裡 | Laravel 裡 |
| --- | --- |
| 圖書館的地址和鑰匙 | `.env` 的 `DATABASE_URL` |
| 書架設計圖 | `database/migrations/*.rs` |
| 照圖釘書架 | `cargo run --bin q1 -- migrate` |
| 登記簿：哪些圖做過了 | `migrations` 資料表、`migrate:status` |
| 書號不能重複 | `.unique()` |
| 上架登記表 | `stocks:add` 指令、`db::table(...).insert(...)` |
| 查詢機 | `stocks:list` 指令、`db::table(...).get()` |

## 原理

### 1. 連上 MySQL

第 1 天已經裝好 MySQL 8 了。`.env` 裡有兩行：

```text
DB_CONNECTION=mysql
DATABASE_URL=mysql://root@127.0.0.1/passion
```

`DATABASE_URL` 的格式是 `mysql://帳號:密碼@主機/資料庫`。課程預設 `root` 沒有密碼。你安裝時有設密碼的話，改成：

```text
DATABASE_URL=mysql://root:你的密碼@127.0.0.1/passion
```

密碼裡有 `@`、`:`、`/` 這些符號的話要換成 `%40`、`%3A`、`%2F`。

`src/config/database.rs` 是今天新加的，它說「預設用 MySQL，沒寫 `DATABASE_URL` 就連 `passion` 資料庫」，然後讓 `.env` 覆蓋：

```rust
#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database.default = env.get("DB_CONNECTION").unwrap_or_else(|| "mysql".to_owned());
    database
        .add_connection("mysql", ConnectionConfig::new("mysql://root@127.0.0.1/passion"))
        .apply_env(env);

    database
}
```

`#[config::section]` 會被 Laravel 自動找到，因為它在叫 `app` 的函式庫裡（第 9 天說的「Laravel 用 `app` 這個名字找程式碼」）。

從今天開始，第 12～28 天都用同一個 `passion` 資料庫。每天的遷移都包含前一天的，所以換到下一天的資料夾，再 `migrate` 一次就會補上新的資料表。

### 2. 遷移：用 Rust 寫資料表的樣子

`database/migrations/2026_12_15_000000_create_stocks_table.rs`：

```rust
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stocks", |table| {
            table.id();
            table.string("code").length(10).unique();
            table.string("name");
            table.string("kind").length(10);
            table.timestamps();
        })
        .await
}
```

- `table.id()`：自動編號的主鍵 `id`。
- `.unique()`：代號不能重複。
- `table.string("kind")`：第 4 天的 `StockKind` 存成文字 `common`、`etf`（`#[serde(rename_all = "snake_case")]` 決定的）。
- `table.timestamps()`：`created_at`、`updated_at` 兩個欄位。

另一個檔案建立 `daily_prices`，存每支股票每天的價格：

```rust
table.foreign_id("stock_id").constrained().cascade_on_delete();
table.date("date");
table.decimal("open", 8, 2);
// high、low、close、change 一樣
table.big_integer("volume");

table.unique(["stock_id", "date"]);
```

`foreign_id(...).constrained()` 指向 `stocks` 表的 `id`，刪掉一支股票時它的價格也一起刪（`cascade_on_delete`）。價格用 `decimal(8, 2)`：總共 8 位數、小數 2 位，跟 Rust 的 `Decimal` 一樣不會跑掉。一支股票一天只能有一筆價格（`unique(["stock_id", "date"])`）。

`src/app.rs` 加了一行，把這個資料夾裡的遷移在**編譯時**包進程式：

```rust
.with_migrations(laravel::db::migrations!("database/migrations"))
```

所以新增遷移檔之後要重新編譯（`cargo run` 會自動做）。檔名前面的日期決定執行順序。

```shell
cargo run --bin q1 -- migrate          # 執行還沒做過的遷移
cargo run --bin q1 -- migrate:status   # 看哪些做過了
cargo run --bin q1 -- migrate:fresh    # 全部刪掉重來（資料會不見！）
```

第一次 `migrate` 時 `passion` 資料庫還不存在，Laravel 會幫你建立。

### 3. 自己的指令

```rust
/// 新增一支股票
#[command("stocks:add")]
async fn add_stock(
    /// 代號，例如 2301
    code: String,
    /// 名稱，例如 小島半導體
    name: String,
    console: &mut Console,
) -> laravel::Result<()> {
```

`#[command]` 把一個 `async fn` 變成指令。參數就是命令列參數，`///` 註解會變成 `--help` 的說明。加上 `#[arg(long)]` 就變成 `--etf` 這種選項（`bool` 是開關，`Option<T>` 是可以不給的值）。`console` 用來輸出：`line`、`info`、`success`、`error`。

指令寫在 `src/` 裡時 Laravel 會自動找到。寫在練習檔裡，要多告訴它「也找這個檔案」：

```rust
app::configure()
    .with_services(|services| {
        services.discover(env!("CARGO_CRATE_NAME"));
    })
    .run()
```

`env!("CARGO_CRATE_NAME")` 在 `q1.rs` 裡是 `"q1"`。

### 4. `db::table`：直接對資料表下指令

新增：

```rust
db::table("stocks")
    .insert(values! {
        code: &code,
        name: &name,
        kind: kind,
        created_at: now,
        updated_at: now,
    })
    .await?;
```

查詢：先定義一個 struct 接一列資料，再組條件：

```rust
#[derive(db::FromRow)]
struct StockRow {
    code: String,
    name: String,
    kind: StockKind,
}

let stocks: Vec<StockRow> = db::table("stocks")
    .select(["code", "name", "kind"])
    .filter(col("kind").eq(StockKind::Etf))
    .order_by(col("code").asc())
    .get()
    .await?;
```

查詢在 `.await` 之前只是一個普通的值，可以先存在變數裡，再一步一步加條件（題 2 的 `--etf` 就是這樣）。值都是用參數傳給資料庫的，不用擔心 SQL injection。

`db::table` 什麼都要自己寫：欄位名字、時間。明天的 Model 會幫我們做這些事。

## 對照 trade-system

trade-system 的 `database/migrations/2026_12_02_140100_create_stocks_table.rs` 和我們的一模一樣：

```rust
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stocks", |table| {
            table.id();
            table.string("code").length(10).unique();
            table.string("name");
            table.string("kind").length(10);
            table.timestamps();
        })
        .await
}
```

`daily_prices` 也一樣。它後來還有一個 `2026_12_10_150000_add_market_to_stocks_table.rs`，替股票加上「台股或美股」的欄位：資料表上線之後要改，就再寫一個新的遷移，而不是去改舊的。

它的 `src/config/database.rs` 預設資料庫叫 `trade_system`，其他一樣。

## 常見錯誤

### `values!` 用了 `=>`

```text
error: no rules expected `=>`
   --> src/main.rs:4:47
    |
  4 |     db::table("stocks").insert(values! { code => code }).await?;
    |                                               ^^ no rules expected this token in macro call
    |
note: while trying to match `:`
```

`data!`（給模板）用 `=>`，`values!`（給資料庫）用 `:`。兩個都會用到，很容易搞混。

### 連不上資料庫

```text
couldn't acquire a connection to database `mysql`: error returned from database: 1045 (28000): Access denied for user 'root'@'localhost' (using password: YES)
```

帳號或密碼不對，檢查 `.env` 的 `DATABASE_URL`。如果是 `Connection refused`，MySQL 沒有在跑，照第 1 天的步驟啟動它。

### 忘了 `migrate`

```text
Table 'passion.stocks' doesn't exist (Connection: mysql, Driver: MySQL, SQL: select `code`, `name`, `kind` from `stocks` order by `code` asc)
```

先 `cargo run --bin q1 -- migrate`。錯誤訊息會附上 Laravel 送出的 SQL，很適合拿來除錯。

### 重複的代號

```text
Duplicate entry '2301' for key 'stocks.stocks_code_unique' (Connection: mysql, Driver: MySQL, SQL: insert into `stocks` (`code`, `name`, `kind`, `created_at`, `updated_at`) values (?, ?, ?, ?, ?))
```

這是 `.unique()` 在保護資料。明天會先查查看有沒有，第 14 天的 `upsert` 則可以一次「有就更新、沒有就新增」。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1 -- stocks:add 2301 小島半導體` | `cargo run --example q1 -- stocks:add 2301 小島半導體` |
| 題 2 | `cargo run --bin q2 -- stocks:list` | `cargo run --example q2 -- stocks:list` |

先準備 `.env` 和金鑰（第 9 天的步驟），然後 `cargo run --bin q1 -- migrate`。

### 題 1：新增股票的指令

寫 `stocks:add`。參考解答：

```text
$ cargo run --example q1 -- stocks:add 2301 小島半導體
已新增 2301 小島半導體（Common）
$ cargo run --example q1 -- stocks:add 0099 練習台灣五十
已新增 0099 練習台灣五十（Etf）
$ cargo run --example q1 -- stocks:add 9105 練習存託憑證
9105 不在我們交易的範圍
```

少給參數時，指令會自己說明用法：

```text
missing required arguments:
  <CODE>
  <NAME>

Usage: q1 stocks:add [OPTIONS] <CODE> <NAME>
```

### 題 2：列出股票的指令

寫 `stocks:list`。新增了上面兩支之後，參考解答：

```text
$ cargo run --example q2 -- stocks:list
0099 練習台灣五十（Etf）
2301 小島半導體（Common）
共 2 支
$ cargo run --example q2 -- stocks:list --etf
0099 練習台灣五十（Etf）
共 1 支
```

`cargo run --example q2 -- stocks:list --help` 會印出 `--etf` 的說明「只列出 ETF」，那是 `///` 註解。

## 小結

- `.env` 的 `DATABASE_URL` 決定連到哪個資料庫；設定寫在 `src/config/database.rs`。
- 遷移用 Rust 描述資料表，`migrate` 執行還沒做過的；上線後要改就寫新的遷移。
- `#[command]` 寫指令，參數和選項自動變成命令列介面；練習檔裡的指令要 `discover`。
- `db::table` 搭配 `values!`（冒號）新增、`FromRow` struct 接查詢結果。

## 延伸閱讀

- Laravel for Rust 文件：`docs/database.md`、`docs/migrations.md`、`docs/schema.md`、`docs/queries.md`、`docs/console.md`
