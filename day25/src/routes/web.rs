use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{dashboard, order_previews, orders, registrations, sessions, stocks, welcome};

/// 整個網站的路由。分成幾組，練習可以只拿需要的那幾組。
pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    members(route);
    trading(route);
}

/// 註冊、登入、登出和資產頁。
pub fn members(route: &mut Router) {
    // 已經登入的人不用再註冊、登入。
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);

        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    // 要登入才能用。
    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", sessions::destroy);
    });
}

/// 股票和下單，都要登入。
pub fn trading(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.get("/stocks", stocks::index);
        route.get("/stocks/{stock}", stocks::show);
        route.post("/stocks/{stock}/watch", stocks::watch::store);
        route.delete("/stocks/{stock}/watch", stocks::watch::destroy);
        route.post("/order-previews", order_previews::store);
        route.get("/orders", orders::index);
        route.post("/orders", orders::store);
        route.delete("/orders/{order}", orders::destroy);
    });
}
