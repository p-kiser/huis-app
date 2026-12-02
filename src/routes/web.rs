use laravel::prelude::*;

use crate::http::handlers::items;

pub fn routes(route: &mut Router) {
    route.redirect("/", "/items");

    route.get("/items", items::index);
    route.post("/items", items::store);
    route.delete("/items/{item}", items::destroy);

    route.fallback(async || laravel::abort(404));
}
