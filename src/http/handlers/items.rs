use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::Item;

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
    let items = Item::query().latest(Item::created_at).get().await?;

    Ok(inertia::render("Items/Index", props! { items }))
}

pub async fn store(Valid(input): Valid<NewItem>) -> laravel::Result<Redirect> {
    create!(Item { ..input }).await?;

    Ok(redirect!(index))
}

pub async fn destroy(item: Item) -> laravel::Result<Redirect> {
    item.delete().await?;

    Ok(redirect!(index))
}
