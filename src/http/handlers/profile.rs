use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;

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

pub async fn update_password(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<PasswordInput>,
) -> laravel::Result<Redirect> {
    update!(user {
        password: &input.password
    })
    .await?;

    Ok(redirect!(edit).with("status", "profile.passwordSaved"))
}
