//! Shared helpers for the HTTP tests.

use app::models::{Household, User};

/// A household with one member, the user most tests act as.
pub async fn household_with_member() -> laravel::Result<(Household, User)> {
    let household = Household::factory().create().await?;
    let user = User::factory().create().await?;
    household.members().attach(&user).await?;

    Ok((household, user))
}
