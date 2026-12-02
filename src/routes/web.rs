use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{items, personal_items, sessions};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/items");

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/items", items::index);
        route.post("/items", items::store);
        route.delete("/items/{item}", items::destroy);

        route.get("/items/personal", personal_items::index);
        route.post("/items/personal", personal_items::store);
    });

    route.fallback(async || laravel::abort(404));
}
