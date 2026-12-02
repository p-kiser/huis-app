use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::items::NewItem;
use crate::models::{Item, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let items = Item::query()
        .filter(Item::user_id.eq(user.id))
        .latest(Item::created_at)
        .get()
        .await?;

    Ok(inertia::render("Items/Index", props! { items, list => "personal" }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewItem>,
) -> laravel::Result<Redirect> {
    create!(Item {
        user_id: Some(user.id),
        ..input
    })
    .await?;

    Ok(redirect!(index))
}
