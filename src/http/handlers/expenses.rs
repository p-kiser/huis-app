use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, joined, update};
use laravel::prelude::*;
use laravel::time::civil;
use laravel::validation::{Field, RuleError, ValidationRule};
use serde::Serialize;

use crate::balances::{Entry, balances, settle};
use crate::models::{Category, Expense, ExpenseKind, ExpensePart, ExpensePolicy, Household, User};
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

/// The household's expenses, newest first. Membership is checked by `ensure_member`.
pub async fn index(Authenticated(user): Authenticated<User>, household: Household) -> laravel::Result<Page> {
    let expenses = Expense::query()
        .filter(Expense::household_id.eq(household.id))
        .with(Expense::participants)
        .latest(Expense::spent_on)
        .latest(Expense::id)
        .get()
        .await?;

    // Balances over everything, and the payments that would settle them.
    let entries: Vec<Entry> = expenses
        .iter()
        .map(|expense| Entry {
            paid_by: expense.paid_by,
            amount: expense.amount,
            parts: expense
                .participants
                .iter()
                .map(|participant| (participant.id, participant.join.amount))
                .collect(),
        })
        .collect();
    let settlements = settle(&balances(&entries));

    // Which entries the current user may change (see `Expense::editable_by`).
    let editable: Vec<i64> = expenses
        .iter()
        .filter(|expense| expense.editable_by(&user))
        .map(|expense| expense.id)
        .collect();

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
            editable,
            settlements,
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
    let (amount, parts) = amount_and_parts(&input, &members)?;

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

        save_parts(&expense, &members, &parts).await
    })
    .await?;

    Ok(redirect!(index, &household))
}

/// `{expense}` must belong to `{household}` (scope_bindings on the route).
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

    let members = household.users().get().await?;
    let (amount, parts) = amount_and_parts(&input, &members)?;

    db::transaction(async |_| {
        update!(expense {
            title: &input.title,
            amount,
            spent_on: input.spent_on,
            category: Some(input.category),
            paid_by: input.paid_by,
        })
        .await?;

        save_parts(&expense, &members, &parts).await
    })
    .await?;

    Ok(redirect!(index, &household))
}

pub async fn store_transfer(
    Authenticated(user): Authenticated<User>,
    household: Household,
    Valid(input): Valid<TransferInput>,
) -> laravel::Result<Redirect> {
    let members = household.users().get().await?;
    let (amount, receiver) = transfer_amount_and_receiver(&input, &members)?;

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

        save_parts(&transfer, &members, &[(receiver, amount)]).await
    })
    .await?;

    Ok(redirect!(index, &household))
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

    let members = household.users().get().await?;
    let (amount, receiver) = transfer_amount_and_receiver(&input, &members)?;

    db::transaction(async |_| {
        update!(expense {
            amount,
            spent_on: input.spent_on,
            paid_by: input.from,
        })
        .await?;

        save_parts(&expense, &members, &[(receiver, amount)]).await
    })
    .await?;

    Ok(redirect!(index, &household))
}

/// Expenses and transfers alike.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    household: Household,
    expense: Expense,
) -> laravel::Result<Redirect> {
    user.authorize(ExpensePolicy::delete, &expense).await?;

    // The parts go with it (ON DELETE CASCADE).
    expense.delete().await?;

    Ok(redirect!(index, &household))
}

/// The amount in Rappen and each participant's part, after checking that payer
/// and participants are members. The form only offers members, so anything
/// else is a tampered request and gets a plain 422.
fn amount_and_parts(input: &ExpenseInput, members: &[User]) -> laravel::Result<(i64, Vec<(i64, i64)>)> {
    let is_member = |id: i64| members.iter().any(|member| member.id == id);
    if !is_member(input.paid_by) || !input.participants.iter().all(|&id| is_member(id)) {
        laravel::abort!(422);
    }

    // Both checked by the validation, so neither fails anymore.
    let Ok(amount) = parse_chf(&input.amount) else {
        laravel::abort!(422);
    };
    let Ok(parts) = split_equally(amount, &input.participants, input.paid_by) else {
        laravel::abort!(422);
    };

    Ok((amount, parts))
}

/// The amount in Rappen and the receiver of a transfer. Sender and receiver must
/// be two different members; the form doesn't offer anything else.
fn transfer_amount_and_receiver(input: &TransferInput, members: &[User]) -> laravel::Result<(i64, i64)> {
    let is_member = |id: i64| members.iter().any(|member| member.id == id);
    if !is_member(input.from) || !is_member(input.to) || input.from == input.to {
        laravel::abort!(422);
    }

    let Ok(amount) = parse_chf(&input.amount) else {
        laravel::abort!(422);
    };

    Ok((amount, input.to))
}

/// Replaces the expense's parts: participants not in `parts` are removed.
async fn save_parts(expense: &Expense, members: &[User], parts: &[(i64, i64)]) -> laravel::Result<()> {
    let rows: Vec<_> = parts
        .iter()
        .map(|(user_id, amount)| {
            let participant = members
                .iter()
                .find(|member| member.id == *user_id)
                .expect("checked by amount_and_parts");
            (participant, joined!(ExpensePart { amount: *amount }))
        })
        .collect();

    expense.participants().sync(rows).await?;

    Ok(())
}
