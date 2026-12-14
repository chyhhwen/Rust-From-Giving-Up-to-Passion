use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;

use crate::http::handlers::dashboard;
use crate::models::User;

/// 註冊表單。
#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required.message("請輸入姓名。"), max_length(255).message("姓名最多 :max 個字。"))]
    name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("請輸入電子郵件。"),
        email.message("電子郵件格式不正確。"),
        max_length(255).message("電子郵件最多 :max 個字。"),
        unique(User::email).message("這個電子郵件已經註冊過了。"),
    )]
    email: String,
    #[validate(
        required.message("請輸入密碼。"),
        password.message("密碼至少要 8 個字元。"),
        confirmed.message("兩次輸入的密碼不一致。"),
        invalid = "密碼太長，請縮短一點。",
    )]
    password: Password,
}

pub async fn create() -> View {
    view("auth.register", ())
}

/// 建立使用者（密碼會自動雜湊），登入，然後到資產頁。
pub async fn store(auth: Auth<User>, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;

    Ok(redirect!(dashboard::show).with("status", format!("歡迎，{}！你有 1,000,000 元可以練習。", user.name)))
}
