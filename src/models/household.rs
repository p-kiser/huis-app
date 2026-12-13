use laravel::auth::{Access, policy};
use laravel::db;
use laravel::model::{BelongsToMany, Faker, HasMany, IntoCreate, create, factory, join_row, joined, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Expense, Item, Note, RecurringExpense, User};

/// A household: the people who share lists, notes and expenses.
#[model(route_key = "slug")]
pub struct Household {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    /// The active members: everything of the household is theirs.
    #[belongs_to_many(filter = Membership::left_at.is_null())]
    pub members: BelongsToMany<User, Membership>,
    /// Former members too: their names stay on the expenses they shared.
    #[belongs_to_many]
    pub all_members: BelongsToMany<User, Membership>,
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
    /// `user`'s membership, if they're an active member.
    pub async fn membership_of(&self, user: &User) -> laravel::Result<Option<Membership>> {
        Ok(self.members().joined().find(user.id).await?.map(|member| member.join))
    }

    /// Whether `user` is an active member.
    pub async fn has_member(&self, user: &User) -> laravel::Result<bool> {
        Ok(self.membership_of(user).await?.is_some())
    }

    /// Whether `user` is an active member with the owner role.
    pub async fn is_owned_by(&self, user: &User) -> laravel::Result<bool> {
        Ok(self
            .membership_of(user)
            .await?
            .is_some_and(|membership| membership.role == Role::Owner))
    }

    /// Why `member` can't leave, if they can't.
    pub async fn leave_problem(&self, member: &User) -> laravel::Result<Option<LeaveProblem>> {
        if self.members().count().await? == 1 {
            return Ok(Some(LeaveProblem::OnlyMember));
        }
        if self.is_owned_by(member).await? && self.owner_count().await? == 1 {
            return Ok(Some(LeaveProblem::LastOwner));
        }

        Ok(None)
    }

    pub async fn owner_count(&self) -> laravel::Result<u64> {
        self.members()
            .query()
            .filter(Membership::role.eq(Role::Owner))
            .count()
            .await
    }

    /// Ends `member`'s membership. The expenses they shared stay, so no balance changes.
    /// What only concerns them goes: their personal list, and their part in recurring
    /// expenses (templates they pay, or that nobody shares anymore, are deleted).
    pub async fn remove(&self, member: &User) -> laravel::Result<()> {
        db::transaction(async |_| {
            self.members()
                .update_join_row(
                    member,
                    joined!(Membership {
                        left_at: laravel::now()
                    }),
                )
                .await?;

            self.items().filter(Item::user_id.eq(member.id)).delete().await?;

            self.recurring_expenses()
                .filter(RecurringExpense::paid_by.eq(member.id))
                .delete()
                .await?;
            for recurring in self.recurring_expenses().get().await? {
                recurring.participants().detach(member).await?;
                if recurring.participants().count().await? == 0 {
                    recurring.delete().await?;
                }
            }

            Ok(())
        })
        .await
    }
}

/// A household always keeps an owner, and its only member deletes it instead of leaving.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeaveProblem {
    OnlyMember,
    LastOwner,
}

impl LeaveProblem {
    /// A translation key (resources/js/i18n/locales).
    pub fn message(self) -> &'static str {
        match self {
            LeaveProblem::OnlyMember => "errors.household.onlyMember",
            LeaveProblem::LastOwner => "errors.household.lastOwner",
        }
    }
}

/// What a member may do in a household (the `household_user.role` column).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Renames and deletes the household, changes roles, removes members.
    Owner,
    #[default]
    Member,
}

/// A user's membership in a household (the `household_user` join table).
/// Kept while the household exists: leaving sets `left_at`.
#[join_row(table = "household_user")]
pub struct Membership {
    #[default]
    pub role: Role,
    #[default]
    pub left_at: Option<Timestamp>,
}

pub struct HouseholdPolicy;

/// Owners manage the household; every member may leave it.
#[policy]
impl HouseholdPolicy {
    pub async fn update(user: &User, household: &Household) -> laravel::Result<Access> {
        Self::owner(user, household).await
    }

    pub async fn delete(user: &User, household: &Household) -> laravel::Result<Access> {
        Self::owner(user, household).await
    }

    /// Changing a member's role.
    pub async fn update_member(user: &User, household: &Household) -> laravel::Result<Access> {
        Self::owner(user, household).await
    }

    /// Leaving yourself, or removing someone else as an owner.
    pub async fn remove_member(user: &User, household: &Household, member: &User) -> laravel::Result<Access> {
        if user.id == member.id {
            return Ok(Access::allow());
        }

        Self::owner(user, household).await
    }
}

impl HouseholdPolicy {
    async fn owner(user: &User, household: &Household) -> laravel::Result<Access> {
        if household.is_owned_by(user).await? {
            Ok(Access::allow())
        } else {
            Ok(Access::deny("errors.household.ownersOnly"))
        }
    }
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
