//! 迷你交易系統，到第 17 天為止：第一週的交易規則、匯入 MySQL 的股價、股票頁、試算表單，和會員註冊、登入。
//! 第 18 天新加了委託（orders）和持股（holdings）兩張表和模型，還沒有頁面用到它們。

pub mod actions;
mod app;
mod config;
mod console;
pub mod http;
pub mod market;
pub mod models;
pub mod routes;

pub use app::{base, configure};
