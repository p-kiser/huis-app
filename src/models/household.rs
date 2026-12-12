use laravel::model::{BelongsToMany, Faker, HasMany, IntoCreate, create, factory, join_row, model};
use laravel::time::Timestamp;

use crate::models::{Expense, Item, Note, RecurringExpense, User};

/// A household: the people who share lists, notes and expenses.
#[model(route_key = "slug")]
pub struct Household {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub users: BelongsToMany<User, Membership>,
    #[has_many]
    pub items: HasMany<Item>,
    #[has_many]
    pub notes: HasMany<Note>,
    #[has_many]
    pub expenses: HasMany<Expense>,
    #[has_many]
    pub recurring_expenses: HasMany<RecurringExpense>,
}

impl Household {
    /// Whether `user` belongs to this household.
    pub async fn has_member(&self, user: &User) -> laravel::Result<bool> {
        let member = self.users().query().filter(User::id.eq(user.id)).first().await?;

        Ok(member.is_some())
    }
}

/// A user's membership in a household (the `household_user` join table).
#[join_row(table = "household_user")]
pub struct Membership {
    /// `owner` or `member`; the database defaults to `member`.
    #[default]
    pub role: String,
}

#[factory(Household)]
pub struct HouseholdFactory;

impl HouseholdFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Household> {
        let name = fake.unique().word();

        create!(Household {
            slug: slugify(&name),
            name: &name,
        })
    }
}

/// Slugs that would clash with the app's own top-level routes and public/ directories.
/// `the_apps_own_paths_are_reserved_slugs` (tests/households.rs) checks it's complete.
const RESERVED_SLUGS: &[&str] = &[
    "build",
    "households",
    "icons",
    "items",
    "login",
    "logout",
    "profile",
    "settings",
    "up",
];

/// Turns a display name into a URL-safe slug: "Hüsli Bärn" -> "huesli-baern".
pub fn slugify(name: &str) -> String {
    let mut slug = String::new();

    for c in name.trim().to_lowercase().chars() {
        match c {
            'a'..='z' | '0'..='9' => slug.push(c),
            'ä' => slug.push_str("ae"),
            'ö' => slug.push_str("oe"),
            'ü' => slug.push_str("ue"),
            'ß' => slug.push_str("ss"),
            'à' | 'á' | 'â' => slug.push('a'),
            'è' | 'é' | 'ê' | 'ë' => slug.push('e'),
            'ì' | 'í' | 'î' | 'ï' => slug.push('i'),
            'ò' | 'ó' | 'ô' => slug.push('o'),
            'ù' | 'ú' | 'û' => slug.push('u'),
            'ç' => slug.push('c'),
            // Everything else becomes a single dash between words.
            _ if !slug.is_empty() && !slug.ends_with('-') => slug.push('-'),
            _ => {}
        }
    }

    slug.trim_end_matches('-').to_string()
}

/// Why a slug can't be used, if it can't.
pub fn slug_problem(slug: &str) -> Option<&'static str> {
    if slug.is_empty() || slug.len() > 50 {
        Some("must be between 1 and 50 characters")
    } else if !slug
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        Some("may only contain a-z, 0-9 and -")
    } else if slug.starts_with('-') || slug.ends_with('-') {
        Some("must not start or end with -")
    } else if RESERVED_SLUGS.contains(&slug) {
        Some("is reserved")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_handles_spaces_umlauts_and_punctuation() {
        assert_eq!(slugify("Sunny House"), "sunny-house");
        assert_eq!(slugify("Hüsli Bärn"), "huesli-baern");
        assert_eq!(slugify("  Café & Co.  "), "cafe-co");
        assert_eq!(slugify("WG 3"), "wg-3");
    }

    #[test]
    fn slug_problems_are_detected() {
        assert_eq!(slug_problem("sunny-house"), None);
        assert!(slug_problem("").is_some());
        assert!(slug_problem("Love").is_some());
        assert!(slug_problem("-love").is_some());
        assert!(slug_problem("login").is_some());
    }
}
