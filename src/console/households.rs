use laravel::console::{Console, command};
use laravel::model::{create, joined};
use laravel::time::Timestamp;

use crate::models::{Household, Membership, Role, User, slug_problem, slugify};

/// Create a household.
#[command("household:create")]
pub async fn create_household(
    /// Display name, e.g. "Sunny House".
    name: String,
    /// URL slug; generated from the name if omitted.
    #[arg(long)]
    slug: Option<String>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let display_name = name.trim();
    let slug = slug.unwrap_or_else(|| slugify(display_name));

    if let Some(problem) = slug_problem(&slug) {
        console.error(format!("The slug `{slug}` {problem}."));

        return Ok(1);
    }

    if Household::first_where(Household::slug.eq(&slug)).await?.is_some() {
        console.error(format!("A household with the slug `{slug}` already exists."));

        return Ok(1);
    }

    create!(Household {
        slug: &slug,
        name: display_name,
    })
    .await?;

    console.success(format!("Household `{display_name}` created: /{slug}"));

    Ok(0)
}

/// Add an existing user to a household.
#[command("household:add-user")]
pub async fn add_user_to_household(
    /// Slug of the household, e.g. sunny-house.
    household: String,
    /// Email address of the user.
    email: String,
    /// Add the user as owner instead of member.
    #[arg(long)]
    owner: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(household) = Household::first_where(Household::slug.eq(&household)).await? else {
        console.error(format!("There is no household `{household}`."));

        return Ok(1);
    };

    let email = email.trim().to_lowercase();
    let Some(user) = User::first_where(User::email.eq(&email)).await? else {
        console.error(format!("There is no user `{email}`."));

        return Ok(1);
    };

    if household.has_member(&user).await? {
        console.error(format!("`{email}` is already a member of `{}`.", household.name));

        return Ok(1);
    }

    let (role, role_name) = if owner {
        (Role::Owner, "owner")
    } else {
        (Role::Member, "member")
    };
    let membership = joined!(Membership {
        role,
        left_at: None::<Timestamp>,
    });
    // A former member comes back: their old membership row is reused.
    if household.all_members().joined().find(user.id).await?.is_some() {
        household.all_members().update_join_row(&user, membership).await?;
    } else {
        household.members().attach((&user, membership)).await?;
    }

    console.success(format!("`{email}` added to `{}` as {role_name}.", household.name));

    Ok(0)
}
