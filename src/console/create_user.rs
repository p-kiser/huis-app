use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::User;

/// Create a user who can log in.
#[command("user:create")]
pub async fn create_user(console: &mut Console) -> laravel::Result<u8> {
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

    create!(User {
        name: &name,
        email: &email,
        password: &password,
        email_verified_at: laravel::now(),
    })
    .await?;

    console.success(format!("User `{email}` created."));

    Ok(0)
}
