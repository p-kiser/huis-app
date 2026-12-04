use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::http::handlers::lists;
use crate::models::User;

/// Start page: the list of the user's first household.
#[laravel::auth::page(home)]
pub async fn home(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let Some(household) = user.households().query().first().await? else {
        laravel::abort!(404, "Du bist noch in keinem Haus.");
    };

    Ok(redirect!(lists::index, &household))
}
