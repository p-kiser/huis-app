use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Household, Locale, Theme, User};

pub struct HandleInertiaRequests;

/// The logged-in user, as every page sees it.
#[derive(Serialize)]
struct CurrentUser {
    id: i64,
    name: String,
    email: String,
    /// `None` until chosen; the browser keeps its own choice until then.
    theme: Option<Theme>,
    locale: Option<Locale>,
}

/// A household in the switcher.
#[derive(Clone, Serialize)]
struct HouseholdLink {
    slug: String,
    name: String,
}

impl inertia::Middleware for HandleInertiaRequests {
    /// Encrypts the page data Inertia keeps in the browser history: after logout,
    /// the back button can't show lists and notes anymore (the key is rotated on logout).
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        let households: Vec<HouseholdLink> = match &user {
            Some(user) => user
                .households()
                .query()
                .order_by(Household::name)
                .get()
                .await?
                .into_iter()
                .map(|household| HouseholdLink {
                    slug: household.slug.clone(),
                    name: household.name.clone(),
                })
                .collect(),
            None => Vec::new(),
        };

        // The household in the URL, taken from the user's own households only:
        // on someone else's household URL, ensure_member answers 404 anyway.
        let household_slug = request.route("household");
        let household = households
            .iter()
            .find(|household| Some(household.slug.as_str()) == household_slug)
            .cloned();

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            user => user.map(|user| CurrentUser {
                id: user.id,
                name: user.name,
                email: user.email,
                theme: user.theme,
                locale: user.locale,
            }),
            households,
            household,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
