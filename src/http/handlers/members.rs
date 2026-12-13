use laravel::auth::Authenticated;
use laravel::model::joined;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::households;
use crate::models::{Household, HouseholdPolicy, Membership, Role, User};

#[laravel::input]
#[validate(authorize(HouseholdPolicy::update_member, route("household")))]
pub struct RoleInput {
    #[validate(invalid = "errors.household.role")]
    pub role: Role,
}

/// Makes a member an owner, or an owner a member again; a household keeps one owner.
pub async fn update(household: Household, input: ValidRequest<RoleInput>) -> laravel::Result<Redirect> {
    let member = member(input.request()).await?;
    if input.role == Role::Member && household.is_owned_by(&member).await? && household.owner_count().await? == 1 {
        invalid!(role => "errors.household.lastOwner");
    }

    household
        .members()
        .update_join_row(&member, joined!(Membership { role: input.role }))
        .await?;

    Ok(redirect!(households::edit, &household))
}

/// Leaving the household yourself, or removing someone as an owner (see `Household::remove`).
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    household: Household,
    request: Request,
) -> laravel::Result<Redirect> {
    let member = member(&request).await?;
    user.authorize(HouseholdPolicy::remove_member, (&household, &member))
        .await?;
    if let Some(problem) = household.leave_problem(&member).await? {
        invalid!(member => problem.message());
    }

    household.remove(&member).await?;

    if member.id == user.id {
        Ok(redirect!(households::home).with("status", "household.left"))
    } else {
        Ok(redirect!(households::edit, &household).with("status", "household.memberRemoved"))
    }
}

/// The `{member}` in the URL. scope_bindings on the route group finds it through
/// `Household::members`, so it must be an active member of `{household}` (404 otherwise).
async fn member(request: &Request) -> laravel::Result<User> {
    request.model("member").await
}
