//! 迷你交易系統，到第 15 天為止：第一週的交易規則、匯入 MySQL 的股價，和可以搜尋的股票頁。

pub mod actions;
mod app;
mod config;
mod console;
pub mod http;
pub mod market;
pub mod models;
pub mod routes;

pub use app::configure;
