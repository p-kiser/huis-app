use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Household, Item, User};

/// Messages are translation keys (resources/js/i18n/locales); the frontend translates them.
#[laravel::input(fills = Item)]
#[validate(authenticated)]
pub struct NewItem {
    #[validate(
        required.message("errors.item.required"),
        max_length(100).message("errors.item.tooLong")
    )]
    pub name: String,
    #[validate(
        required.message("errors.amount.range"),
        min_value(1).message("errors.amount.range"),
        max_value(99).message("errors.amount.range"),
        invalid = "errors.amount.range"
    )]
    pub amount: i32,
}

/// The household's shared list. Membership is checked by `ensure_member`;
/// the household itself reaches the page as a shared prop (HandleInertiaRequests).
pub async fn index(household: Household) -> laravel::Result<Page> {
    let items = Item::query()
        .filter(Item::household_id.eq(household.id))
        .filter(Item::user_id.is_null())
        .latest(Item::created_at)
        .get()
        .await?;

    Ok(inertia::render("Items/Index", props! { items, list => "household" }))
}

/// The logged-in user's personal list within the household.
pub async fn personal(household: Household, Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let items = Item::query()
        .filter(Item::household_id.eq(household.id))
        .filter(Item::user_id.eq(user.id))
        .latest(Item::created_at)
        .get()
        .await?;

    Ok(inertia::render("Items/Index", props! { items, list => "personal" }))
}

pub async fn store(household: Household, Valid(input): Valid<NewItem>) -> laravel::Result<Redirect> {
    create!(Item {
        household: &household,
        ..input
    })
    .await?;

    Ok(redirect!(index, &household))
}

pub async fn store_personal(
    household: Household,
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewItem>,
) -> laravel::Result<Redirect> {
    create!(Item {
        household: &household,
        user_id: Some(user.id),
        ..input
    })
    .await?;

    Ok(redirect!(personal, &household))
}
