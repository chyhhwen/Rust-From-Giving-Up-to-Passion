//! Day 17 題 2：只有登入的人能看的頁面
//!
//! 執行你的練習：cargo run --bin q2，然後打開 http://127.0.0.1:8000/account
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 題 1 的答案已經在下面了。今天把它變得像一個真的網站：
//!   1. account::show(user: Authenticated<User>)：回傳 view("account", data! { user => &*user })。
//!   2. 路由分兩組：
//!      route.middleware(RedirectIfAuthenticated).group(...) 放註冊和登入（已經登入的人不用再來），
//!      route.middleware(Authenticate).group(...) 放 /account 和登出。
//!   3. 在 sessions::create 上面加 #[laravel::auth::page(login)]，Authenticate 才知道要把沒登入的人帶去哪。
//!      練習檔裡的要在 main 加 .with_auth(|auth, _| { auth.discover(env!("CARGO_CRATE_NAME")); })。
//!   4. 登入成功改成 Redirect::intended(stocks::index, ())：被擋下來才來登入的，回到原本要去的頁面。
//!   5. 同一個電子郵件和 IP 一分鐘錯 5 次就擋下來，顯示「登入失敗次數過多，請稍後再試。」
//!      用 laravel::rate_limit 的 check、hit、clear，key 用 format!("login:{}|{}", email, IP)。
//!      要拿到 IP 需要 Request，所以 Valid<Login> 改成 ValidRequest<Login>，用 login.request().ip()。
//! 提示：Authenticate、RedirectIfAuthenticated 在 laravel::auth。

#![allow(unused_variables, unused_imports, dead_code)]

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

mod account {
    use app::models::User;
    use laravel::prelude::*;
    use laravel::view::View;

    /// 只有登入的人看得到。`Authenticated<User>` 一定拿得到使用者。
    pub async fn show(user: Authenticated<User>) -> View {
        todo!("題 2：我的帳戶")
    }
}

fn routes(route: &mut Router) {
    // 題 2：把下面的路由分成兩組，再加上 /account。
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
