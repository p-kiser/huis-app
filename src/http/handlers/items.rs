use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::personal_items;
use crate::models::{Item, ItemPolicy, User};

#[laravel::input(fills = Item)]
#[validate(authenticated)]
pub struct NewItem {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(required, min_value(1), max_value(99))]
    pub amount: i32,
}

#[laravel::auth::page(home)]
pub async fn index() -> laravel::Result<Page> {
    let items = Item::query()
        .filter(Item::user_id.is_null())
        .latest(Item::created_at)
        .get()
        .await?;

    Ok(inertia::render("Items/Index", props! { items, list => "household" }))
}

pub async fn store(Valid(input): Valid<NewItem>) -> laravel::Result<Redirect> {
    create!(Item { ..input }).await?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, item: Item) -> laravel::Result<Redirect> {
    user.authorize(ItemPolicy::delete, &item).await?;

    let personal = item.user_id.is_some();
    item.delete().await?;

    Ok(if personal {
        redirect!(personal_items::index)
    } else {
        redirect!(index)
    })
}
