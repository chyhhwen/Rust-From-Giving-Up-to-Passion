//! 迷你交易系統，第 29 天做完的版本：第一週的交易規則、匯入 MySQL 的股價、股票頁，
//! 會員註冊、登入，和要登入才能用的下單（試算、確認、送出委託，鎖住使用者才扣錢），
//! 委託列表和取消，自選股，匯入股價後的收盤撮合（成交或失效），資產頁，
//! 每天從證交所下載股價的排程，漲跌停的檢查，和測試（tests/）。

pub mod actions;
mod app;
mod config;
mod console;
pub mod http;
pub mod market;
pub mod models;
pub mod routes;
pub mod testing;

pub use app::{base, configure};
