use laravel::prelude::*;
use laravel::view::View;

use crate::models::User;

/// 只有登入的人看得到。`Authenticated<User>` 一定拿得到使用者。
pub async fn show(user: Authenticated<User>) -> View {
    view("account", data! { user => &*user })
}
