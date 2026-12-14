use laravel::prelude::*;
use laravel::view::View;

use crate::market;

/// 首頁。
pub async fn show() -> View {
    view("welcome", data! { starting_cash => market::STARTING_CASH })
}
