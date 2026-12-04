use laravel::auth::Authenticated;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::{Household, User};

/// Lets only members of the `{household}` in the URL through. Everyone else
/// gets a 404, so outsiders can't even tell whether a household exists.
/// Applied to the whole route group, so a new route can't forget the check.
#[middleware]
pub async fn ensure_member(
    Authenticated(user): Authenticated<User>,
    household: Household,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if !household.has_member(&user).await? {
        laravel::abort!(404);
    }

    Ok(next.run(request).await)
}
