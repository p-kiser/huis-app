use laravel::prelude::*;

use crate::http::handlers::{items, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/items", items::index);
    route.post("/items", items::store);

    route.fallback(async || laravel::abort(404));
}
