//! Day 17 題 2 參考解答
//!
//! 執行：cargo run --example q2，然後打開 http://127.0.0.1:8000/account

use std::process::ExitCode;

use laravel::auth::{Authenticate, RedirectIfAuthenticated};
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
    use laravel::rate_limit::{self, Limit};
    use laravel::validation::{ValidRequest, invalid};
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

        // 被擋下來才來登入的，回到原本要去的頁面；不然到股票列表。
        Ok(Redirect::intended(stocks::index, ()))
    }

    pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
        auth.logout().await?;

        Ok(redirect!(create))
    }
}

mod account {
    use app::models::User;
    use laravel::prelude::*;
    use laravel::view::View;

    /// 只有登入的人看得到。`Authenticated<User>` 一定拿得到使用者。
    pub async fn show(user: Authenticated<User>) -> View {
        view("account", data! { user => &*user })
    }
}

fn routes(route: &mut Router) {
    // 已經登入的人不用再註冊、登入，帶他離開。
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);

        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    // 要登入才能用。
    route.middleware(Authenticate).group(|route| {
        route.get("/account", account::show);
        route.post("/logout", sessions::destroy);
    });
}

fn main() -> ExitCode {
    app::configure()
        .with_auth(|auth, _| {
            // 讓 Laravel 在這個檔案裡找 #[laravel::auth::page(login)]。寫在 src/ 裡的就不用這行。
            auth.discover(env!("CARGO_CRATE_NAME"));
        })
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .run()
}
