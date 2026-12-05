use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::http::handlers::lists;
use crate::models::User;

/// Start page: the list of the user's first household.
#[laravel::auth::page(home)]
pub async fn home(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let Some(household) = user.households().query().first().await? else {
        // A translation key, like the validation messages; the error page translates it.
        laravel::abort!(404, "errors.noHousehold");
    };

    Ok(redirect!(lists::index, &household))
}
