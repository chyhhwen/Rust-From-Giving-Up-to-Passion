//! 迷你交易系統，到第 14 天為止：第一週的交易規則、一個還在蓋的網站，和用 prices:import 匯入 MySQL 的股價。

pub mod actions;
mod app;
mod config;
mod console;
pub mod http;
pub mod market;
pub mod models;
pub mod routes;

pub use app::configure;
