use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::http::handlers::lists;
use crate::models::{Household, Item, ItemPolicy, User};

/// Removes a bought item. The route group uses `scope_bindings`, so `{item}` must
/// belong to `{household}`; items of other households are "not found".
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    household: Household,
    item: Item,
) -> laravel::Result<Redirect> {
    user.authorize(ItemPolicy::delete, &item).await?;

    let personal = item.user_id.is_some();
    item.delete().await?;

    Ok(if personal {
        redirect!(lists::personal, &household)
    } else {
        redirect!(lists::index, &household)
    })
}
