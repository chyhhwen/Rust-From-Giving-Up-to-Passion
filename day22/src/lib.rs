//! 迷你交易系統，到第 21 天為止：第一週的交易規則、匯入 MySQL 的股價、股票頁，
//! 會員註冊、登入，和要登入才能用的下單（試算、確認、送出委託，鎖住使用者才扣錢），
//! 委託列表和取消，自選股。

pub mod actions;
mod app;
mod config;
mod console;
pub mod http;
pub mod market;
pub mod models;
pub mod routes;

pub use app::{base, configure};
