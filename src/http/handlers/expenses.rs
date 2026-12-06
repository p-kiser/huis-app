use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil;
use laravel::validation::{Field, RuleError, ValidationRule};
use serde::Serialize;

use crate::balances::{Entry, balances, settle};
use crate::models::{Category, CreatorOrPayer, Expense, ExpenseKind, ExpensePolicy, Household, User};
use crate::money::parse_chf;

/// A member as the expense forms need it: for "paid by" and "who shares".
#[derive(Serialize)]
pub struct Member {
    pub id: i64,
    pub name: String,
}

/// The household's members for the forms.
pub async fn members_of(household: &Household) -> laravel::Result<Vec<Member>> {
    Ok(household
        .users()
        .get()
        .await?
        .into_iter()
        .map(|user| Member {
            id: user.id,
            name: user.name,
        })
        .collect())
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

    let members = members_of(&household).await?;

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
    let (amount, participants) = amount_and_participants(members, &input.amount, input.paid_by, &input.participants)?;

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
    let (amount, participants) = amount_and_participants(members, &input.amount, input.paid_by, &input.participants)?;

    db::transaction(async |_| {
        update!(expense {
            title: &input.title,
            amount,
            spent_on: input.spent_on,
            category: Some(input.category),
            paid_by: input.paid_by,
        })
        .await?;

        expense.split_between(&participants).await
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
    let (amount, receiver) = transfer_amount_and_receiver(&input, members)?;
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
    let (amount, receiver) = transfer_amount_and_receiver(&input, members)?;
    let receiver = [receiver];

    db::transaction(async |_| {
        update!(expense {
            amount,
            spent_on: input.spent_on,
            paid_by: input.from,
        })
        .await?;

        expense.split_between(&receiver).await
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

/// Aborts with 422 unless every id is one of `members`. The forms only offer members,
/// so anything else is a tampered request and gets no friendly message.
pub(crate) fn require_members(members: &[User], ids: impl IntoIterator<Item = i64>) -> laravel::Result<()> {
    for id in ids {
        if !members.iter().any(|member| member.id == id) {
            laravel::abort!(422);
        }
    }

    Ok(())
}

/// An amount the `Amount` rule already accepted, in Rappen (422 if it somehow isn't one).
pub(crate) fn validated_amount(amount: &str) -> laravel::Result<i64> {
    let Ok(rappen) = parse_chf(amount) else {
        laravel::abort!(422);
    };

    Ok(rappen)
}

/// The amount in Rappen and the members sharing an expense (payer and participants
/// checked to be members).
pub(crate) fn amount_and_participants(
    members: Vec<User>,
    amount: &str,
    paid_by: i64,
    participant_ids: &[i64],
) -> laravel::Result<(i64, Vec<User>)> {
    require_members(
        &members,
        std::iter::once(paid_by).chain(participant_ids.iter().copied()),
    )?;

    let participants = members
        .into_iter()
        .filter(|member| participant_ids.contains(&member.id))
        .collect();

    Ok((validated_amount(amount)?, participants))
}

/// The amount in Rappen and the receiver of a transfer between two different members.
fn transfer_amount_and_receiver(input: &TransferInput, members: Vec<User>) -> laravel::Result<(i64, User)> {
    require_members(&members, [input.from, input.to])?;
    if input.from == input.to {
        laravel::abort!(422);
    }

    let receiver = members
        .into_iter()
        .find(|member| member.id == input.to)
        .expect("checked by require_members");

    Ok((validated_amount(&input.amount)?, receiver))
}
