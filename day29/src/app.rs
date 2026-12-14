use laravel::foundation::ApplicationBuilder;
use laravel::{Application, model};

use crate::http::middleware::share_user;
use crate::models::User;
use crate::{market, routes};

/// 設定整個網站。`src/bin/` 裡的練習會在這之上再加自己的路由。
pub fn configure() -> ApplicationBuilder {
    base().with_routing(|routing, _| {
        routing.web(routes::web::routes).health("/up");
    })
}

/// 跟 [`configure`] 一樣，只是還沒有路由。練習要換掉已經有的路由時用這個，
/// 再從 [`routes::web`] 拿需要的那幾組，不然同一個網址會被註冊兩次。
pub fn base() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_auth(|auth, _| {
            // 用 session 記住誰登入了，使用者存在 users 資料表（User 模型）。
            auth.session::<model::Users<User>>();
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(share_user);
            });
        })
        .with_views(|views, _| {
            views.minijinja(|environment| {
                environment.add_filter("twd", market::format_twd);
            });
        })
}
