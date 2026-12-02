use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Item {
    pub id: i64,
    pub user_id: Option<i64>,
    pub name: String,
    #[default]
    pub amount: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Item)]
pub struct ItemFactory;

impl ItemFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Item> {
        create!(Item {
            name: fake.word(),
            amount: fake.number(1..=5),
        })
    }
}
