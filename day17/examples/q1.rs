//! Day 17 題 1 參考解答
//!
//! 先建立 users 資料表：cargo run --example q1 -- migrate
//! 執行：cargo run --example q1，然後打開 http://127.0.0.1:8000/register

use std::process::ExitCode;

use laravel::prelude::*;

mod registrations {
    use app::http::handlers::stocks;
    use app::models::User;
    use laravel::auth::Auth;
    use laravel::hash::Password;
    use laravel::model::create;
    use laravel::prelude::*;
    use laravel::view::View;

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

    /// 建立使用者（密碼會自動雜湊），登入，然後到股票列表。
    pub async fn store(auth: Auth<User>, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
        let user = create!(User {
            name: &form.name,
            email: &form.email,
            password: &form.password,
        })
        .await?;

        auth.login(&user).await?;

        Ok(redirect!(stocks::index).with("status", format!("歡迎，{}！你有 1,000,000 元可以練習。", user.name)))
    }
}

mod sessions {
    use app::http::handlers::stocks;
    use app::models::User;
    use laravel::auth::Auth;
    use laravel::hash::Password;
    use laravel::prelude::*;
    use laravel::validation::invalid;
    use laravel::view::View;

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

    pub async fn create() -> View {
        view("auth.login", ())
    }

    /// 帳號密碼對了就登入。錯的時候不說是哪一個錯，免得別人用來試出誰有註冊。
    pub async fn store(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
        let Some(user) = auth.validate(&form.email, &form.password).await? else {
            invalid!(email => "電子郵件或密碼錯誤。");
        };

        auth.login(&user).await?;

        Ok(redirect!(stocks::index))
    }

    pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
        auth.logout().await?;

        Ok(redirect!(create))
    }
}

fn routes(route: &mut Router) {
    route.get("/register", registrations::create);
    route.post("/register", registrations::store);

    route.get("/login", sessions::create);
    route.post("/login", sessions::store);
    route.post("/logout", sessions::destroy);
}

fn main() -> ExitCode {
    app::configure()
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
