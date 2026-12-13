use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil;

use crate::expenses::balances::{household_balances, settle};
use crate::expenses::members::{eligible, members_of, sharing};
use crate::expenses::money::{Amount, parse_chf};
use crate::expenses::month::Month;
use crate::expenses::recurrence;
use crate::models::{Category, CreatorOrPayer, Expense, ExpenseKind, ExpensePolicy, Household, User};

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

/// A settle-up payment from one member to another: stored as an expense of kind
/// `transfer`, paid by `from`, with `to` as the only participant.
#[laravel::input]
#[validate(authenticated)]
pub struct TransferInput {
    #[validate(invalid = "errors.transfer.from")]
    pub from: i64,
    #[validate(invalid = "errors.transfer.to")]
    pub to: i64,
    #[validate(required.message("errors.expense.amount"), Amount)]
    pub amount: String,
    #[validate(required.message("errors.expense.date"), invalid = "errors.expense.date")]
    pub spent_on: civil::Date,
}

/// `?month=2026-12`; missing or invalid means the current month.
#[laravel::query]
pub struct MonthQuery {
    #[serde(default)]
    pub month: Option<String>,
}

/// One month of the household's expenses, newest first, and the balance over all of
/// them. Membership is checked by `ensure_member`.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    household: Household,
    Query(query): Query<MonthQuery>,
) -> laravel::Result<Page> {
    let current = Month::of(recurrence::today()?);
    let month = query.month.as_deref().and_then(Month::parse).unwrap_or(current);

    // Only this month is loaded (the index on household_id, spent_on serves it).
    let expenses = household
        .expenses()
        .filter(Expense::spent_on.ge(month.first_day()))
        .filter(Expense::spent_on.le(month.last_day()))
        .with(Expense::participants)
        .latest(Expense::spent_on)
        .latest(Expense::id)
        .get()
        .await?;

    // The balance covers everything, computed by the database.
    let settlements = settle(&household_balances(household.id).await?);

    // Which entries the current user may change (see `CreatorOrPayer`).
    let editable: Vec<i64> = expenses
        .iter()
        .filter(|expense| expense.editable_by(&user))
        .map(|expense| expense.id)
        .collect();

    Ok(inertia::render(
        "Expenses/Index",
        props! {
            month => month.to_string(),
            previous => month.previous().to_string(),
            // No paging into the future: nothing is there yet (recurring ones come when due).
            next => (month < current).then(|| month.next().to_string()),
            expenses,
            editable,
            settlements,
            members => members_of(&household).await?,
            categories => Category::ALL.iter().map(|category| category.key()).collect::<Vec<_>>(),
        },
    ))
}

/// Back to the list, at the month of the entry that was just saved or deleted, so
/// the user sees where it went (it may be in another month than the one shown).
fn to_month(household: &Household, day: civil::Date) -> laravel::Result<Redirect> {
    Ok(Redirect::to(format!(
        "{}?month={}",
        route!(index, household)?,
        Month::of(day)
    )))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    household: Household,
    Valid(input): Valid<ExpenseInput>,
) -> laravel::Result<Redirect> {
    let (amount, participants) = amount_and_participants(&input, eligible(&household, None).await?)?;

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

        expense.split_between(&participants).await
    })
    .await?;

    to_month(&household, input.spent_on)
}

/// `{expense}` must belong to `{household}` (scope_bindings on the route group).
pub async fn update(
    Authenticated(user): Authenticated<User>,
    household: Household,
    mut expense: Expense,
    Valid(input): Valid<ExpenseInput>,
) -> laravel::Result<Redirect> {
    user.authorize(ExpensePolicy::update, &expense).await?;
    // Transfers have their own form and route.
    if expense.kind != ExpenseKind::Expense {
        laravel::abort!(404);
    }

    let (amount, participants) = amount_and_participants(&input, eligible(&household, Some(&expense)).await?)?;

    db::transaction(async |_| {
        update!(expense {
            title: &input.title,
            amount,
            spent_on: input.spent_on,
            category: Some(input.category),
            paid_by: input.paid_by,
            updated_by: user.id,
        })
        .await?;

        expense.split_between(&participants).await
    })
    .await?;

    to_month(&household, input.spent_on)
}

pub async fn store_transfer(
    Authenticated(user): Authenticated<User>,
    household: Household,
    Valid(input): Valid<TransferInput>,
) -> laravel::Result<Redirect> {
    let (amount, receiver) = transfer_amount_and_receiver(&input, &household).await?;
    let receiver = [receiver];

    db::transaction(async |_| {
        let transfer = create!(Expense {
            household: &household,
            kind: ExpenseKind::Transfer,
            // The list shows "from → to"; a transfer has no title of its own.
            title: "",
            amount,
            spent_on: input.spent_on,
            category: None::<Category>,
            paid_by: input.from,
            created_by: user.id,
        })
        .await?;

        transfer.split_between(&receiver).await
    })
    .await?;

    to_month(&household, input.spent_on)
}

/// `{expense}` must be a transfer of `{household}`.
pub async fn update_transfer(
    Authenticated(user): Authenticated<User>,
    household: Household,
    mut expense: Expense,
    Valid(input): Valid<TransferInput>,
) -> laravel::Result<Redirect> {
    user.authorize(ExpensePolicy::update, &expense).await?;
    if expense.kind != ExpenseKind::Transfer {
        laravel::abort!(404);
    }

    let (amount, receiver) = transfer_amount_and_receiver(&input, &household).await?;
    let receiver = [receiver];

    db::transaction(async |_| {
        update!(expense {
            amount,
            spent_on: input.spent_on,
            paid_by: input.from,
            updated_by: user.id,
        })
        .await?;

        expense.split_between(&receiver).await
    })
    .await?;

    to_month(&household, input.spent_on)
}

/// Expenses and transfers alike.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    household: Household,
    expense: Expense,
) -> laravel::Result<Redirect> {
    user.authorize(ExpensePolicy::delete, &expense).await?;

    // The parts go with it (ON DELETE CASCADE).
    let spent_on = expense.spent_on;
    expense.delete().await?;

    to_month(&household, spent_on)
}

/// The amount in Rappen and the members sharing the expense. The forms only offer
/// eligible members, so anyone else is a tampered request: 422, no friendly message.
fn amount_and_participants(input: &ExpenseInput, eligible: Vec<User>) -> laravel::Result<(i64, Vec<User>)> {
    let Some(participants) = sharing(eligible, input.paid_by, &input.participants) else {
        laravel::abort!(422);
    };

    // The `Amount` rule accepted it already.
    Ok((parse_chf(&input.amount)?, participants))
}

/// The amount in Rappen and the receiver of a transfer between two different members.
/// One of them may be a former member: settling up with someone who left is allowed.
async fn transfer_amount_and_receiver(input: &TransferInput, household: &Household) -> laravel::Result<(i64, User)> {
    let members = household.all_members().joined().get().await?;
    let parties: Vec<_> = members
        .into_iter()
        .filter(|member| member.id == input.from || member.id == input.to)
        .collect();
    if input.from == input.to || parties.len() != 2 || parties.iter().all(|party| party.join.left_at.is_some()) {
        laravel::abort!(422);
    }

    let receiver = parties
        .into_iter()
        .find(|party| party.id == input.to)
        .expect("one of the two parties")
        .model;

    Ok((parse_chf(&input.amount)?, receiver))
}
