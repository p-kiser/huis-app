use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, joined};
use laravel::prelude::*;
use laravel::time::civil;
use laravel::validation::{Field, RuleError, ValidationRule};
use serde::Serialize;

use crate::models::{Category, Expense, ExpenseKind, ExpensePart, Household, User};
use crate::money::{parse_chf, split_equally};

/// A member as the expense form needs it: for "paid by" and "who shares".
#[derive(Serialize)]
struct Member {
    id: i64,
    name: String,
}

/// An amount as people type it (`12,50`, `1'234.50`); see `money::parse_chf`.
pub struct Amount;

impl ValidationRule for Amount {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()).map(parse_chf) {
            Some(Ok(_)) => Ok(()),
            _ => Err(field.reject("errors.expense.amount")),
        }
    }
}

/// Messages are translation keys (resources/js/i18n/locales); the frontend translates them.
#[laravel::input]
#[validate(authenticated)]
pub struct ExpenseInput {
    #[validate(
        required.message("errors.expense.titleRequired"),
        max_length(200).message("errors.expense.titleTooLong")
    )]
    pub title: String,
    /// As typed; parsed into Rappen by the handler.
    #[validate(required.message("errors.expense.amount"), Amount)]
    pub amount: String,
    #[validate(required.message("errors.expense.date"), invalid = "errors.expense.date")]
    pub spent_on: civil::Date,
    #[validate(invalid = "errors.expense.category")]
    pub category: Category,
    #[validate(invalid = "errors.expense.paidBy")]
    pub paid_by: i64,
    #[validate(
        required.message("errors.expense.participants"),
        max_items(50),
        distinct
    )]
    pub participants: Vec<i64>,
}

/// The household's expenses, newest first. Membership is checked by `ensure_member`.
pub async fn index(household: Household) -> laravel::Result<Page> {
    let expenses = Expense::query()
        .filter(Expense::household_id.eq(household.id))
        .latest(Expense::spent_on)
        .latest(Expense::id)
        .get()
        .await?;

    let members: Vec<Member> = household
        .users()
        .get()
        .await?
        .into_iter()
        .map(|user| Member {
            id: user.id,
            name: user.name,
        })
        .collect();

    Ok(inertia::render(
        "Expenses/Index",
        props! {
            expenses,
            members,
            categories => Category::ALL.iter().map(|category| category.key()).collect::<Vec<_>>(),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    household: Household,
    Valid(input): Valid<ExpenseInput>,
) -> laravel::Result<Redirect> {
    let members = household.users().get().await?;

    // The form only offers members; anything else is a tampered request.
    let is_member = |id: i64| members.iter().any(|member| member.id == id);
    if !is_member(input.paid_by) || !input.participants.iter().all(|&id| is_member(id)) {
        laravel::abort!(422);
    }

    // Both checked by the validation above, so neither fails anymore.
    let Ok(amount) = parse_chf(&input.amount) else {
        laravel::abort!(422);
    };
    let Ok(parts) = split_equally(amount, &input.participants, input.paid_by) else {
        laravel::abort!(422);
    };

    // The expense and its parts are saved together or not at all.
    db::transaction(async |_| {
        let expense = create!(Expense {
            household: &household,
            kind: ExpenseKind::Expense,
            title: &input.title,
            amount,
            spent_on: input.spent_on,
            category: Some(input.category),
            paid_by: input.paid_by,
            created_by: user.id,
        })
        .await?;

        for (user_id, part) in &parts {
            let participant = members
                .iter()
                .find(|member| member.id == *user_id)
                .expect("checked above");
            expense
                .participants()
                .attach((participant, joined!(ExpensePart { amount: *part })))
                .await?;
        }

        Ok(())
    })
    .await?;

    Ok(redirect!(index, &household))
}
