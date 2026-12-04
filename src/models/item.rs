use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Household, User};

#[model]
pub struct Item {
    pub id: i64,
    pub household_id: i64,
    pub user_id: Option<i64>,
    pub name: String,
    #[default]
    pub amount: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub household: BelongsTo<Household>,
}

#[factory(Item)]
pub struct ItemFactory;

impl ItemFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Item> {
        create!(Item {
            household: Household::factory(),
            name: fake.word(),
            amount: fake.number(1..=5),
        })
    }
}

pub struct ItemPolicy;

#[policy]
impl ItemPolicy {
    /// Household items may be removed by everyone, personal items only by their owner.
    /// Other users' personal items are hidden as "not found".
    pub fn delete(user: &User, item: &Item) -> Access {
        match item.user_id {
            None => Access::allow(),
            Some(owner) if owner == user.id => Access::allow(),
            Some(_) => Access::deny_as_not_found(),
        }
    }
}
