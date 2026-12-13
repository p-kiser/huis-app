use laravel::console::{Console, command};
use laravel::model::{create, joined};

use crate::models::{Household, Membership, Role, User};

/// Create a user who can log in.
#[command("user:create")]
pub async fn create_user(
    /// Add the new user to this household (slug), e.g. sunny-house.
    #[arg(long)]
    household: Option<String>,
    /// Add the user to the household as owner instead of member.
    #[arg(long, requires = "household")]
    owner: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    // Check the household first, so nobody types a password for nothing.
    let household = match household {
        Some(slug) => match Household::first_where(Household::slug.eq(&slug)).await? {
            Some(household) => Some(household),
            None => {
                console.error(format!("There is no household `{slug}`."));

                return Ok(1);
            }
        },
        None => None,
    };

    let name = console.ask("Name").required(true).await?;

    let email = console
        .ask("Email address")
        .required(true)
        .validate(|email: &String| {
            if email.contains('@') {
                Ok(())
            } else {
                Err("Enter an email address.")
            }
        })
        .await?
        .trim()
        .to_lowercase();

    if User::first_where(User::email.eq(&email)).await?.is_some() {
        console.error(format!("A user with `{email}` already exists."));

        return Ok(1);
    }

    let password = console
        .password("Password")
        .required(true)
        .validate(|password: &String| {
            if password.len() >= 8 {
                Ok(())
            } else {
                Err("Use at least eight characters.")
            }
        })
        .await?;

    let confirmation = console.password("Confirm password").required(true).await?;

    if password != confirmation {
        console.error("The passwords don't match.");

        return Ok(1);
    }

    let user = create!(User {
        name: &name,
        email: &email,
        password: &password,
        email_verified_at: laravel::now(),
    })
    .await?;

    console.success(format!("User `{email}` created."));

    if let Some(household) = household {
        let (role, role_name) = if owner {
            (Role::Owner, "owner")
        } else {
            (Role::Member, "member")
        };
        household
            .members()
            .attach((&user, joined!(Membership { role })))
            .await?;

        console.success(format!("`{email}` added to `{}` as {role_name}.", household.name));
    }

    Ok(0)
}
