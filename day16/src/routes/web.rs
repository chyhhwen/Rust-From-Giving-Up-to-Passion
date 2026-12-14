use laravel::prelude::*;

use crate::http::handlers::{stocks, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/stocks", stocks::index);
    route.get("/stocks/{stock}", stocks::show);
}
