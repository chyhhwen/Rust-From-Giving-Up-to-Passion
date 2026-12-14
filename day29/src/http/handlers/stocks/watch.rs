use laravel::db::{self, values};
use laravel::prelude::*;

use crate::models::{Stock, User};

pub async fn store(user: Authenticated<User>, stock: Stock) -> laravel::Result<Redirect> {
    // 按鈕按兩次時 `attach` 會因為重複而失敗，所以用 insert_or_ignore。
    db::table("stock_user")
        .insert_or_ignore(values! { user_id: user.id, stock_id: stock.id })
        .await?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, stock: Stock) -> laravel::Result<Redirect> {
    user.watched_stocks().detach(&stock).await?;

    Ok(Redirect::back())
}
