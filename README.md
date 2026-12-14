# Rust 從放棄到熱情：30 天用 Laravel for Rust 做出迷你交易系統

「[Rust 從入門到放棄](https://github.com/chyhhwen/Rust-From-Getting-Started-to-Giving-Up)」的續集。每天約 1 小時、共 30 天，用 [Laravel for Rust](https://crates.io/crates/laravel-rust) 從零做出一個簡化版的 [trade-system](https://github.com/chyhhwen/trade-system)：註冊拿 100 萬虛擬現金、下限價委託、收盤後用證交所的股價撮合、看資產和損益。最後一天替真正的 trade-system 加一個功能。

## 事前準備

這門課假設你上過「從入門到放棄」，會 struct、enum、trait、`Result` 和迭代器。不需要會 PHP 或 Laravel。

1. Rust 1.99 以上：`rustup update`，再 `rustc --version` 確認。
2. MySQL 8：從第 12 天開始要用，安裝方法在 [Day 1](day01/README.md)。
3. 下載這個 repo，在根目錄跑一次 `cargo check --workspace --all-targets`，看到 `Finished` 就可以從 [Day 1](day01/README.md) 開始讀。

> 課程鎖在 `laravel-rust` **0.1.4**，也就是 trade-system 用的版本。框架還在 0.x，請不要自己升級。

## 怎麼使用

整個 repo 是一個 Cargo workspace，每一天都是一個獨立的套件：

```text
day18/
├─ README.md       ← 當天的課程內容
├─ Cargo.toml
├─ .env.example    ← 第 9 天以後：複製成 .env 再用
├─ src/            ← 「到昨天為止」的迷你交易系統
├─ src/bin/q1.rs   ← 你的練習檔：把 todo!() 換成你的程式碼
└─ examples/q1.rs  ← 參考解答
```

先進到某一天的資料夾再執行：

```text
cd day18
cargo run --bin q1        # 跑你自己寫的練習
cargo run --example q1    # 跑參考解答
```

每天的 `src/` 都比前一天多一點：昨天的參考解答，今天就搬進 `src/`。第 12～29 天共用同一個 `passion` 資料庫，換到下一天的資料夾再 `migrate` 一次就會補上新的資料表。

> 請不要在根目錄用 `cargo build` 一次編譯全部：每一天都有叫 `q1` 的執行檔，會互相覆蓋。

例外：

- **Day 27、28** 的練習是測試：練習在 `tests/q1.rs`、`tests/q2.rs`，用 `cargo test --test q1` 跑；參考解答用 `cargo test --example q1`。測試會另外建 `passion_testing_1`、`passion_testing_2`……，不會動到 `passion`。
- **Day 29** 題 2 直接改 `src/`，讓 `cargo test --test limits` 通過；`day29/solution/` 是完整的迷你交易系統，用 `cargo run -- serve` 和 `cargo test` 執行。
- **Day 30** 的修改要在 trade-system 裡完成，參考解答是 `day30/trade-system-patch/` 裡的 patch 檔。

`data/` 是第 7 天以後用的練習股價，公司和數字都是編的，見 [data/README.md](data/README.md)。

## 課程大綱

### 第一週：純 Rust 的交易規則

| 天 | 主題 |
| --- | --- |
| [Day 1](day01/README.md) | 課程地圖：從放棄到熱情 |
| [Day 2](day02/README.md) | Decimal 與升降單位 |
| [Day 3](day03/README.md) | 手續費與證交稅 |
| [Day 4](day04/README.md) | 看代號分辨股票種類 |
| [Day 5](day05/README.md) | 撮合規則：委託什麼時候成交 |
| [Day 6](day06/README.md) | 日期、時區和民國年 |
| [Day 7](day07/README.md) | 讀證交所的收盤資料，模擬一週 |

### 第二週：把規則搬進 Laravel

| 天 | 主題 |
| --- | --- |
| [Day 8](day08/README.md) | async：等待的時候做別的事 |
| [Day 9](day09/README.md) | 第一個 Laravel 網站 |
| [Day 10](day10/README.md) | 查詢參數、JSON 和錯誤回應 |
| [Day 11](day11/README.md) | 網頁：模板、版面和過濾器 |
| [Day 12](day12/README.md) | MySQL、遷移和第一個指令 |
| [Day 13](day13/README.md) | Model：用 struct 操作資料表 |
| [Day 14](day14/README.md) | 匯入股價檔：upsert 和預先載入 |

### 第三週：會員和下單

| 天 | 主題 |
| --- | --- |
| [Day 15](day15/README.md) | 股票列表：分頁、搜尋和網址裡的模型 |
| [Day 16](day16/README.md) | 表單：CSRF、驗證和中文錯誤訊息 |
| [Day 17](day17/README.md) | 會員：註冊、登入和只給會員看的頁面 |
| [Day 18](day18/README.md) | 下單：檢查錢和股票，送出委託 |
| [Day 19](day19/README.md) | 同時送出的兩筆委託：transaction 和鎖 |
| [Day 20](day20/README.md) | 我的委託：列表、取消，和誰可以取消 |
| [Day 21](day21/README.md) | 自選股：多對多關聯 |

### 第四週：結算、排程和測試

| 天 | 主題 |
| --- | --- |
| [Day 22](day22/README.md) | 收盤撮合：買進成交 |
| [Day 23](day23/README.md) | 收盤撮合：賣出成交和委託失效 |
| [Day 24](day24/README.md) | 資產頁：現金、持股、損益 |
| [Day 25](day25/README.md) | 排程：每天自己去拿股價 |
| [Day 26](day26/README.md) | HTTP client：從證交所下載股價 |
| [Day 27](day27/README.md) | 測試：讓電腦替你按一遍 |
| [Day 28](day28/README.md) | 把時鐘撥快，請一個假的證交所 |

### 結業

| 天 | 主題 |
| --- | --- |
| [Day 29](day29/README.md) | 專案日：漲跌停，和完整的迷你交易系統 |
| [Day 30](day30/README.md) | 替 trade-system 加一個功能，和接下來 |

富果即時行情、美股和 Inertia + React 前端需要金鑰或 Node.js，沒有放進這 30 天，Day 30 會說怎麼接下去。

## 學習建議

- 先自己寫，卡住超過 15 分鐘再看解答；看完把解答關掉，自己重寫一次。
- 還沒寫的練習檔執行時會停在 `todo!()` 並印出 `not yet implemented`，這是正常的。
- 遇到編譯錯誤，從第一個錯誤開始讀，`help:` 那段通常就是解法。
- 每天 README 的「對照 trade-system」引用的是 trade-system 的 `48258b3`（v7）。

## 授權

本專案以 [Apache License 2.0](LICENSE) 授權。
