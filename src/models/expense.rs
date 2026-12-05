use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, BelongsToMany, Faker, IntoCreate, create, factory, join_row, joined, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, civil};
use serde::{Deserialize, Serialize};

use crate::models::{Household, User};

/// An expense or a settle-up payment between members.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ExpenseKind {
    #[default]
    Expense,
    /// Paid by the debtor, with the creditor as the only participant.
    Transfer,
}

/// Declares the categories once: the enum, its stored keys and the group of each.
macro_rules! categories {
    ($($group:literal => { $($variant:ident = $key:literal),+ $(,)? }),+ $(,)?) => {
        /// What an expense was for. Stored as `group.category` (e.g. `food.groceries`);
        /// the frontend translates the key and picks the icon.
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
        pub enum Category {
            $($(
                #[serde(rename = $key)]
                $variant,
            )+)+
            #[default]
            #[serde(rename = "general.other")]
            GeneralOther,
        }

        impl Category {
            /// Every category, in display order.
            pub const ALL: &'static [Category] = &[$($(Category::$variant,)+)+ Category::GeneralOther];

            /// The stored key, e.g. `food.groceries`.
            pub fn key(self) -> &'static str {
                match self {
                    $($(Category::$variant => $key,)+)+
                    Category::GeneralOther => "general.other",
                }
            }

            /// The group, e.g. `food`.
            pub fn group(self) -> &'static str {
                match self {
                    $($(Category::$variant => $group,)+)+
                    Category::GeneralOther => "general",
                }
            }
        }
    };
}

categories! {
    "utilities" => {
        UtilitiesWater = "utilities.water",
        UtilitiesElectricity = "utilities.electricity",
        UtilitiesHeating = "utilities.heating",
        UtilitiesInternet = "utilities.internet",
        UtilitiesCleaning = "utilities.cleaning",
        UtilitiesSerafe = "utilities.serafe",
        UtilitiesWaste = "utilities.waste",
        UtilitiesSubscriptions = "utilities.subscriptions",
        UtilitiesOther = "utilities.other",
    },
    "home" => {
        HomeRent = "home.rent",
        HomeMortgageInterest = "home.mortgage_interest",
        HomeMaintenance = "home.maintenance",
        HomeSupplies = "home.supplies",
        HomeFurniture = "home.furniture",
        HomeContentsInsurance = "home.contents_insurance",
        HomeOther = "home.other",
    },
    "transport" => {
        TransportCar = "transport.car",
        TransportFuel = "transport.fuel",
        TransportParking = "transport.parking",
        TransportPublic = "transport.public",
        TransportOther = "transport.other",
    },
    "holidays" => {
        HolidaysHotel = "holidays.hotel",
        HolidaysFlights = "holidays.flights",
        HolidaysActivities = "holidays.activities",
        HolidaysOther = "holidays.other",
    },
    "food" => {
        FoodGroceries = "food.groceries",
        FoodRestaurants = "food.restaurants",
        FoodDrinks = "food.drinks",
        FoodOther = "food.other",
    },
    "leisure" => {
        LeisureGoingOut = "leisure.going_out",
        LeisureSport = "leisure.sport",
        LeisureHobbies = "leisure.hobbies",
        LeisureOther = "leisure.other",
    },
    "health" => {
        HealthPharmacy = "health.pharmacy",
        HealthDoctor = "health.doctor",
        HealthOther = "health.other",
    },
    "finance" => {
        FinanceTaxes = "finance.taxes",
        FinanceInsurance = "finance.insurance",
        FinanceOther = "finance.other",
    },
    "general" => {
        GeneralGifts = "general.gifts",
    },
}

#[model]
pub struct Expense {
    pub id: i64,
    pub household_id: i64,
    #[default]
    pub kind: ExpenseKind,
    pub title: String,
    /// In Rappen.
    pub amount: i64,
    #[default]
    pub currency: String,
    pub spent_on: civil::Date,
    pub category: Option<Category>,
    pub paid_by: i64,
    pub created_by: i64,
    /// The recurring expense this one was created from, if any.
    #[default]
    pub recurring_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub household: BelongsTo<Household>,
    #[belongs_to(foreign_key = "paid_by")]
    pub payer: BelongsTo<User>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<User>,
    /// The members who share the expense, each with their part.
    #[belongs_to_many]
    pub participants: BelongsToMany<User, ExpensePart>,
}

impl Expense {
    /// Who may change or delete this entry: whoever recorded it, and whoever paid.
    /// The one place for this rule: used by `ExpensePolicy` and for the UI.
    pub fn editable_by(&self, user: &User) -> bool {
        self.created_by == user.id || self.paid_by == user.id
    }

    /// Replaces the expense's parts (`(user_id, Rappen)`): participants not in `parts`
    /// are removed. Every user in `parts` must be in `users`.
    pub async fn save_parts(&self, users: &[User], parts: &[(i64, i64)]) -> laravel::Result<()> {
        let rows: Vec<_> = parts
            .iter()
            .map(|(user_id, amount)| {
                let participant = users
                    .iter()
                    .find(|user| user.id == *user_id)
                    .expect("every participant is one of the users");
                (participant, joined!(ExpensePart { amount: *amount }))
            })
            .collect();

        self.participants().sync(rows).await?;

        Ok(())
    }
}

/// A participant's part of an expense (the `expense_parts` join table).
#[join_row(table = "expense_parts")]
pub struct ExpensePart {
    /// In Rappen.
    pub amount: i64,
}

pub struct ExpensePolicy;

#[policy]
impl ExpensePolicy {
    /// Creator or payer (see `Expense::editable_by`); everyone else gets a 403.
    pub fn update(user: &User, expense: &Expense) -> Access {
        if expense.editable_by(user) {
            Access::allow()
        } else {
            Access::deny("errors.expense.notYours")
        }
    }

    pub fn delete(user: &User, expense: &Expense) -> Access {
        if expense.editable_by(user) {
            Access::allow()
        } else {
            Access::deny("errors.expense.notYours")
        }
    }
}

#[factory(Expense)]
pub struct ExpenseFactory;

impl ExpenseFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Expense> {
        create!(Expense {
            household: Household::factory(),
            title: fake.word(),
            amount: fake.number(100..=20_000),
            spent_on: civil::date(2026, 12, 1),
            category: Some(Category::FoodGroceries),
            payer: User::factory(),
            creator: User::factory(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_unique_and_start_with_their_group() {
        let mut keys: Vec<&str> = Category::ALL.iter().map(|c| c.key()).collect();
        for category in Category::ALL {
            assert!(category.key().starts_with(&format!("{}.", category.group())));
        }
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), Category::ALL.len());
    }

    #[test]
    fn every_group_has_an_other_category() {
        for category in Category::ALL {
            let other = format!("{}.other", category.group());
            assert!(Category::ALL.iter().any(|c| c.key() == other), "{other} is missing");
        }
    }

    #[test]
    fn the_stored_key_is_the_serde_name() {
        let json = serde_json::to_string(&Category::FoodGroceries).unwrap();
        assert_eq!(json, "\"food.groceries\"");
        assert_eq!(Category::default(), Category::GeneralOther);
    }
}
