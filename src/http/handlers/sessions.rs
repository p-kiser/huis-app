use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::ValidRequest;

use crate::http::handlers::households;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(
        required.message("errors.login.emailRequired"),
        email.message("errors.login.emailInvalid")
    )]
    email: String,
    #[validate(required.message("errors.login.passwordRequired"))]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("Auth/Login", props! {})
}

/// Wrong passwords are limited twice: 5 a minute per email and IP (a typo costs little),
/// and 10 per 15 minutes per email from anywhere, so switching IP addresses (trivial with
/// IPv6) buys no extra guesses: ~1000 a day at most, hopeless against anything but the
/// most common passwords. A limit gives used attempts back one at a time (here one every
/// 90 seconds), so a blocked account can log in again shortly after the guessing stops.
/// Devices that are logged in aren't affected at all.
fn login_limits(login: &ValidRequest<Login>) -> [(String, Limit); 2] {
    [
        (
            format!("login:{}|{}", login.email, login.request().ip()),
            Limit::per_minute(5),
        ),
        (format!("login-account:{}", login.email), Limit::per(10, 15.minutes())),
    ]
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limits = login_limits(&login);

    for (key, limit) in &limits {
        rate_limit::check(key, *limit).await??;
    }

    if let Err(error) = auth
        .attempt(&login.email, &login.password)
        .remember(login.remember)
        .await
    {
        for (key, limit) in &limits {
            rate_limit::hit(key, *limit).await?;
        }
        return Err(error);
    }

    for (key, _) in &limits {
        rate_limit::clear(key).await?;
    }

    Ok(Redirect::intended(households::home, ()))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    // Rotates the history encryption key: older history entries become unreadable.
    inertia::clear_history()?;

    Ok(redirect!(create))
}
