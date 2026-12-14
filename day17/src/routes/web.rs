use laravel::prelude::*;

use crate::http::handlers::{order_previews, stocks, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/stocks", stocks::index);
    route.get("/stocks/{stock}", stocks::show);
    route.post("/order-previews", order_previews::store);
}
