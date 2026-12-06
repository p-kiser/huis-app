use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Locale, Theme, User};

/// Messages are translation keys (resources/js/i18n/locales); the frontend translates them.
#[laravel::input]
#[validate(authenticated)]
pub struct NameInput {
    #[validate(
        required.message("errors.profile.nameRequired"),
        max_length(100).message("errors.profile.nameTooLong")
    )]
    pub name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PasswordInput {
    #[validate(
        required.message("errors.profile.currentPassword"),
        current_password.message("errors.profile.currentPassword")
    )]
    pub current_password: Password,
    /// `confirmed` compares it with `password_confirmation`.
    #[validate(
        required.message("errors.profile.passwordRequired"),
        password.message("errors.profile.passwordWeak"),
        confirmed.message("errors.profile.passwordMismatch")
    )]
    pub password: Password,
}

/// Theme and/or language, saved whenever they're changed in the user menu.
#[laravel::input]
#[validate(authenticated)]
pub struct PreferencesInput {
    #[serde(default)]
    #[validate(invalid = "errors.profile.theme")]
    pub theme: Option<Theme>,
    #[serde(default)]
    #[validate(invalid = "errors.profile.locale")]
    pub locale: Option<Locale>,
}

/// Name and email come from the shared `user` prop; the page needs nothing else.
pub async fn edit() -> Page {
    inertia::render("Profile/Edit", props! {})
}

pub async fn update_name(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<NameInput>,
) -> laravel::Result<Redirect> {
    update!(user {
        name: input.name.trim()
    })
    .await?;

    Ok(redirect!(edit).with("status", "profile.nameSaved"))
}

/// `update_password` hashes and stores the password and keeps this device logged in.
/// Every other session and "remember me" cookie (e.g. on a lost phone) is logged out on
/// its next request: they carry a fingerprint of the old hash.
pub async fn update_password(auth: Auth<User>, Valid(input): Valid<PasswordInput>) -> laravel::Result<Redirect> {
    auth.update_password(&input.password).await?;

    Ok(redirect!(edit).with("status", "profile.passwordSaved"))
}

/// Saves what was sent; a missing field stays as it is. Back to the page the user was on.
pub async fn update_preferences(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<PreferencesInput>,
) -> laravel::Result<Redirect> {
    if let Some(theme) = input.theme {
        update!(user { theme: Some(theme) }).await?;
    }
    if let Some(locale) = input.locale {
        update!(user { locale: Some(locale) }).await?;
    }

    Ok(Redirect::back())
}
