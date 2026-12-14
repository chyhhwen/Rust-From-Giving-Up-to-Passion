//! 迷你交易系統，到第 13 天為止：第一週的交易規則、一個還在蓋的網站，和存在 MySQL 裡的股票。

pub mod actions;
mod app;
mod config;
pub mod http;
pub mod market;
pub mod models;
pub mod routes;

pub use app::configure;
