use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{account, order_previews, registrations, sessions, stocks, welcome};

/// 整個網站的路由。分成幾組，練習可以只拿需要的那幾組。
pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    members(route);
    stocks(route);
}

/// 註冊、登入、登出和帳號頁。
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
        route.get("/account", account::show);
        route.post("/logout", sessions::destroy);
    });
}

/// 股票列表、股票頁和試算。
pub fn stocks(route: &mut Router) {
    route.get("/stocks", stocks::index);
    route.get("/stocks/{stock}", stocks::show);
    route.post("/order-previews", order_previews::store);
}
