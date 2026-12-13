use laravel::auth::{Access, policy};
use laravel::db;
use laravel::model::{BelongsTo, BelongsToMany, Faker, IntoCreate, create, factory, model, update};
use laravel::time::{Timestamp, ToSpan, civil};

use crate::expenses::recurrence::{Interval, backfill_limit, due_dates};
use crate::models::{Category, CreatorOrPayer, Expense, ExpenseKind, Household, User, creator_or_payer};

/// A template for an expense that comes back every month or year (rent, subscriptions).
/// `expenses:recurring` creates the due expenses from it every night.
#[model]
pub struct RecurringExpense {
    pub id: i64,
    pub household_id: i64,
    pub title: String,
    /// In Rappen.
    pub amount: i64,
    pub category: Category,
    pub paid_by: i64,
    pub created_by: i64,
    pub interval: Interval,
    pub starts_on: civil::Date,
    pub ends_on: Option<civil::Date>,
    /// The last date expenses were created for (see the migration).
    #[default]
    pub generated_until: Option<civil::Date>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub household: BelongsTo<Household>,
    #[belongs_to(foreign_key = "paid_by")]
    pub payer: BelongsTo<User>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<User>,
    /// The members who share each generated expense.
    #[belongs_to_many(table = "recurring_expense_participants")]
    pub participants: BelongsToMany<User>,
}

impl RecurringExpense {
    /// Creates the expenses due up to `today` that weren't created yet, and returns how many.
    /// They belong to the template's creator, like an entry they recorded themselves.
    /// Each run continues after `generated_until`, so missed runs are caught up and deleted
    /// expenses stay deleted; nothing older than a year is created.
    pub async fn generate_due(&mut self, today: civil::Date) -> laravel::Result<usize> {
        // Never further back than a year (see `backfill_limit`), whatever the start date says.
        let before_limit = backfill_limit(today).saturating_sub(1.day());
        let after = Some(self.generated_until.map_or(before_limit, |last| last.max(before_limit)));
        let dates = due_dates(self.interval, self.starts_on, self.ends_on, after, today);
        let Some(&last) = dates.last() else {
            return Ok(0);
        };

        let participants = self.participants().get().await?;
        // Nobody left to share it (e.g. all participants were removed): nothing to create.
        if participants.is_empty() {
            return Ok(0);
        }

        db::transaction(async |_| {
            for date in &dates {
                let expense = create!(Expense {
                    household_id: self.household_id,
                    kind: ExpenseKind::Expense,
                    title: &self.title,
                    amount: self.amount,
                    spent_on: *date,
                    category: Some(self.category),
                    paid_by: self.paid_by,
                    created_by: self.created_by,
                    recurring_id: Some(self.id),
                })
                .await?;

                expense.split_between(&participants).await?;
            }

            update!(self {
                generated_until: Some(last)
            })
            .await?;

            Ok(())
        })
        .await?;

        Ok(dates.len())
    }
}

impl CreatorOrPayer for RecurringExpense {
    fn creator_id(&self) -> i64 {
        self.created_by
    }

    fn payer_id(&self) -> i64 {
        self.paid_by
    }
}

pub struct RecurringExpensePolicy;

/// Creator or payer, see `CreatorOrPayer`.
#[policy]
impl RecurringExpensePolicy {
    pub fn update(user: &User, recurring: &RecurringExpense) -> Access {
        creator_or_payer(user, recurring)
    }

    pub fn delete(user: &User, recurring: &RecurringExpense) -> Access {
        creator_or_payer(user, recurring)
    }
}

#[factory(RecurringExpense)]
pub struct RecurringExpenseFactory;

impl RecurringExpenseFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<RecurringExpense> {
        create!(RecurringExpense {
            household: Household::factory(),
            title: fake.word(),
            amount: fake.number(1000..=200_000),
            category: Category::HomeRent,
            payer: User::factory(),
            creator: User::factory(),
            interval: Interval::Monthly,
            starts_on: civil::date(2026, 1, 1),
            ends_on: None::<civil::Date>,
        })
    }
}
