use laravel::auth::{Authenticatable, RememberToken};
use laravel::db;
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Household, LeaveProblem, Membership};

/// The themes in resources/css/app.css.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Hell,
    /// Formerly "rosa" (renamed by a migration).
    Fancy,
    Dunkel,
}

/// The languages in resources/js/i18n (their i18next codes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum Locale {
    #[serde(rename = "de-CH")]
    DeCh,
    #[serde(rename = "en-US")]
    EnUs,
    #[serde(rename = "sq-XK")]
    SqXk,
    /// Levantine Arabic.
    #[serde(rename = "apc")]
    Apc,
}

#[model]
#[derive(Authenticatable)]
/// Serialized (e.g. as a participant of an expense) only with id and name: the other
/// columns are nobody else's business. The logged-in user's own data reaches the
/// frontend through `HandleInertiaRequests` (CurrentUser).
pub struct User {
    pub id: i64,
    pub name: String,
    #[serde(skip_serializing)]
    pub email: String,
    #[serde(skip_serializing)]
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    /// Chosen theme; `None` until the user picks one.
    #[default]
    #[serde(skip_serializing)]
    pub theme: Option<Theme>,
    /// Chosen language; `None` until the user picks one.
    #[default]
    #[serde(skip_serializing)]
    pub locale: Option<Locale>,
    /// Set when the account was deleted; the row stays, anonymized (see `delete_account`).
    #[default]
    #[serde(skip_serializing)]
    pub deleted_at: Option<Timestamp>,
    #[serde(skip_serializing)]
    pub created_at: Timestamp,
    #[serde(skip_serializing)]
    pub updated_at: Timestamp,

    /// The households the user is an active member of.
    #[belongs_to_many(filter = Membership::left_at.is_null())]
    pub households: BelongsToMany<Household, Membership>,
}

impl User {
    /// Deletes the account. Households where the user is the only member go with it;
    /// the others are left (see `Household::remove`). The row stays, anonymized, so the
    /// expenses keep their payer and no balance changes. A new random password logs out
    /// every session and "remember me" cookie. The sole owner of a household with other
    /// members must hand it over first (checked by the caller; fails here otherwise).
    pub async fn delete_account(&mut self) -> laravel::Result<()> {
        let email = format!("deleted-{}@users.invalid", self.id);

        db::transaction(async |_| {
            for household in self.households().get().await? {
                match household.leave_problem(self).await? {
                    Some(LeaveProblem::OnlyMember) => household.delete().await?,
                    Some(LeaveProblem::LastOwner) => laravel::abort!(409),
                    None => household.remove(self).await?,
                }
            }

            update!(self {
                name: "",
                email: &email,
                password: laravel::str::random(64),
                remember_token: None::<RememberToken>,
                theme: None::<Theme>,
                locale: None::<Locale>,
                deleted_at: laravel::now(),
            })
            .await?;

            Ok(())
        })
        .await
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
