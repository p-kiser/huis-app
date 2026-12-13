use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{expenses, households, items, lists, members, notes, profile, recurring, sessions};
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
        route.delete("/profile", profile::destroy);

        // Everything of a household. ensure_member answers 404 to non-members, and
        // scope_bindings makes every `{record}` in these routes belong to `{household}`
        // (others are "not found"), so a new route can't forget either check.
        route.middleware(ensure_member).scope_bindings().group(|route| {
            route.get("/{household}/settings", households::edit);
            route.put("/{household}/settings", households::update);
            route.delete("/{household}", households::destroy);
            // `{member}`: an active member (the filtered `Household::members`).
            route.put("/{household}/members/{member}", members::update);
            route.delete("/{household}/members/{member}", members::destroy);

            route.get("/{household}/lists", lists::index);
            route.post("/{household}/lists", lists::store);
            route.get("/{household}/lists/me", lists::personal);
            route.post("/{household}/lists/me", lists::store_personal);
            route.delete("/{household}/items/{item}", items::destroy);

            route.get("/{household}/notes", notes::index);
            route.post("/{household}/notes", notes::store);
            // Before `{note}`, although a static segment wins anyway.
            route.put("/{household}/notes/order", notes::reorder);
            route.put("/{household}/notes/{note}", notes::update);
            route.delete("/{household}/notes/{note}", notes::destroy);

            route.get("/{household}/expenses", expenses::index);
            route.post("/{household}/expenses", expenses::store);
            route.put("/{household}/expenses/{expense}", expenses::update);
            route.delete("/{household}/expenses/{expense}", expenses::destroy);
            // Recurring expenses; the static segment `recurring` wins over `{expense}`.
            route.get("/{household}/expenses/recurring", recurring::index);
            route.post("/{household}/expenses/recurring", recurring::store);
            route.put("/{household}/expenses/recurring/{recurring_expense}", recurring::update);
            route.delete(
                "/{household}/expenses/recurring/{recurring_expense}",
                recurring::destroy,
            );
            route.post("/{household}/transfers", expenses::store_transfer);
            route.put("/{household}/transfers/{expense}", expenses::update_transfer);
        });
    });

    route.fallback(async || laravel::abort(404));
}
