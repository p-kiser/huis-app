use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{expenses, households, items, lists, notes, profile, recurring, sessions};
use crate::http::middleware::ensure_member;

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", households::home);
        // The list's old URL; installed apps may still start there.
        route.redirect("/items", "/");
        route.post("/logout", sessions::destroy);

        // `profile` is a reserved household slug, so this can't clash with `/{household}`.
        route.get("/profile", profile::edit);
        route.put("/profile", profile::update_name);
        route.put("/profile/password", profile::update_password);
        route.put("/profile/preferences", profile::update_preferences);

        // Everything of a household. ensure_member answers 404 to non-members.
        route.middleware(ensure_member).group(|route| {
            route.get("/{household}/lists", lists::index);
            route.post("/{household}/lists", lists::store);
            route.get("/{household}/lists/me", lists::personal);
            route.post("/{household}/lists/me", lists::store_personal);
            route
                .delete("/{household}/items/{item}", items::destroy)
                .scope_bindings();

            route.get("/{household}/notes", notes::index);
            route.post("/{household}/notes", notes::store);
            // Before `{note}`, although a static segment wins anyway.
            route.put("/{household}/notes/order", notes::reorder);
            route.put("/{household}/notes/{note}", notes::update).scope_bindings();
            route
                .delete("/{household}/notes/{note}", notes::destroy)
                .scope_bindings();

            route.get("/{household}/expenses", expenses::index);
            route.post("/{household}/expenses", expenses::store);
            route
                .put("/{household}/expenses/{expense}", expenses::update)
                .scope_bindings();
            route
                .delete("/{household}/expenses/{expense}", expenses::destroy)
                .scope_bindings();
            // Recurring expenses; the static segment `recurring` wins over `{expense}`.
            route.get("/{household}/expenses/recurring", recurring::index);
            route.post("/{household}/expenses/recurring", recurring::store);
            route
                .put("/{household}/expenses/recurring/{recurring_expense}", recurring::update)
                .scope_bindings();
            route
                .delete(
                    "/{household}/expenses/recurring/{recurring_expense}",
                    recurring::destroy,
                )
                .scope_bindings();
            route.post("/{household}/transfers", expenses::store_transfer);
            route
                .put("/{household}/transfers/{expense}", expenses::update_transfer)
                .scope_bindings();
        });
    });

    route.fallback(async || laravel::abort(404));
}
