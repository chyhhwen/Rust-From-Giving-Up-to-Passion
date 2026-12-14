use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};
use laravel::view::View;

use crate::http::handlers::dashboard;
use crate::models::User;

/// 登入表單。
#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required.message("請輸入電子郵件。"), email.message("電子郵件格式不正確。"))]
    email: String,
    #[validate(required.message("請輸入密碼。"))]
    password: Password,
}

/// `auth::page(login)` 告訴 Laravel：沒登入的人被擋下來時，帶他到這一頁。
#[laravel::auth::page(login)]
pub async fn create() -> View {
    view("auth.login", ())
}

/// 帳號密碼對了就登入。同一個電子郵件和 IP 一分鐘錯 5 次，就先擋下來。
pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    if rate_limit::check(&key, limit).await?.is_err() {
        invalid!(email => "登入失敗次數過多，請稍後再試。");
    }

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;

        invalid!(email => "電子郵件或密碼錯誤。");
    };

    rate_limit::clear(&key).await?;
    auth.login(&user).await?;

    // 被擋下來才來登入的，回到原本要去的頁面；不然到資產頁。
    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(redirect!(create))
}
