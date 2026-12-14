use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::{market, routes};

/// 設定整個網站。`src/bin/` 裡的練習會在這之上再加自己的路由。
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health("/up");
        })
        .with_views(|views, _| {
            views.minijinja(|environment| {
                environment.add_filter("twd", market::format_twd);
            });
        })
}
