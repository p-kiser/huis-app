use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::expenses::balances::household_balances;
use crate::http::handlers::sessions;
use crate::models::{Household, LeaveProblem, Locale, Theme, User};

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

/// The password, to confirm deleting the account.
#[laravel::input]
#[validate(authenticated, form = "deleteAccount")]
pub struct DeleteAccountInput {
    #[validate(
        required.message("errors.profile.currentPassword"),
        current_password.message("errors.profile.currentPassword")
    )]
    pub password: Password,
}

/// What deleting the account does to one of the user's households.
#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Outcome {
    /// The user is its only member.
    Deleted,
    Left,
    /// The user is its only owner: someone else must become owner first.
    Blocked,
}

#[derive(Serialize)]
struct AccountHousehold {
    slug: String,
    name: String,
    outcome: Outcome,
    /// The user's balance there, in Rappen; it stays when they leave.
    balance: i64,
}

/// Name and email come from the shared `user` prop; the page adds what deleting the
/// account would do.
pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Profile/Edit",
        props! {
            account_households => account_households(&user).await?,
        },
    ))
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

/// Deletes the account (see `User::delete_account`) and logs out.
pub async fn destroy(
    Authenticated(mut user): Authenticated<User>,
    auth: Auth<User>,
    Valid(_): Valid<DeleteAccountInput>,
) -> laravel::Result<Redirect> {
    let blocked = account_households(&user)
        .await?
        .iter()
        .any(|household| matches!(household.outcome, Outcome::Blocked));
    if blocked {
        invalid!(password => "errors.profile.soleOwner");
    }

    user.delete_account().await?;
    auth.logout().await?;
    inertia::clear_history()?;

    Ok(redirect!(sessions::create).with("status", "profile.deleted"))
}

async fn account_households(user: &User) -> laravel::Result<Vec<AccountHousehold>> {
    let households = user.households().query().order_by(Household::name).get().await?;

    let mut rows = Vec::with_capacity(households.len());
    for household in households {
        let outcome = match household.leave_problem(user).await? {
            Some(LeaveProblem::OnlyMember) => Outcome::Deleted,
            Some(LeaveProblem::LastOwner) => Outcome::Blocked,
            None => Outcome::Left,
        };
        let balance = household_balances(household.id)
            .await?
            .get(&user.id)
            .copied()
            .unwrap_or(0);

        rows.push(AccountHousehold {
            slug: household.slug,
            name: household.name,
            outcome,
            balance,
        });
    }

    Ok(rows)
}
