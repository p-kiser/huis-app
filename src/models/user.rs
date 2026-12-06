use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Household, Membership};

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
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    /// Chosen theme; `None` until the user picks one.
    #[default]
    pub theme: Option<Theme>,
    /// Chosen language; `None` until the user picks one.
    #[default]
    pub locale: Option<Locale>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub households: BelongsToMany<Household, Membership>,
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
