use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil;

use crate::http::handlers::expenses::{Amount, members_of};
use crate::models::{Category, Household, RecurringExpense, RecurringExpensePolicy, User};
use crate::money::parse_chf;
use crate::recurrence::Interval;

/// Messages are translation keys (resources/js/i18n/locales); the frontend translates them.
#[laravel::input]
#[validate(authenticated)]
pub struct RecurringInput {
    #[validate(
        required.message("errors.expense.titleRequired"),
        max_length(200).message("errors.expense.titleTooLong")
    )]
    pub title: String,
    #[validate(required.message("errors.expense.amount"), Amount)]
    pub amount: String,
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
    #[validate(invalid = "errors.recurring.interval")]
    pub interval: Interval,
    #[validate(required.message("errors.expense.date"), invalid = "errors.expense.date")]
    pub starts_on: civil::Date,
    #[validate(
        after_or_equal(starts_on).message("errors.recurring.endsBeforeStart"),
        invalid = "errors.expense.date"
    )]
    pub ends_on: Option<civil::Date>,
}

/// The household's recurring expenses.
pub async fn index(Authenticated(user): Authenticated<User>, household: Household) -> laravel::Result<Page> {
    let recurring = RecurringExpense::query()
        .filter(RecurringExpense::household_id.eq(household.id))
        .with(RecurringExpense::participants)
        .order_by(RecurringExpense::title)
        .get()
        .await?;

    let editable: Vec<i64> = recurring
        .iter()
        .filter(|template| template.editable_by(&user))
        .map(|template| template.id)
        .collect();

    Ok(inertia::render(
        "Expenses/Recurring",
        props! {
            recurring,
            editable,
            members => members_of(&household).await?,
            categories => Category::ALL.iter().map(|category| category.key()).collect::<Vec<_>>(),
        },
    ))
}

/// Saves the template and creates the expenses that are already due, so they show
/// up right away instead of after the next nightly run.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    household: Household,
    Valid(input): Valid<RecurringInput>,
) -> laravel::Result<Redirect> {
    let (amount, participants) = checked(&input, &household).await?;

    db::transaction(async |_| {
        let mut recurring = create!(RecurringExpense {
            household: &household,
            title: &input.title,
            amount,
            category: input.category,
            paid_by: input.paid_by,
            created_by: user.id,
            interval: input.interval,
            starts_on: input.starts_on,
            ends_on: input.ends_on,
        })
        .await?;

        recurring.participants().sync(&participants).await?;
        recurring.generate_due(today()?).await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(index, &household))
}

/// Changes apply to expenses created from now on; existing ones stay as they are.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    household: Household,
    mut recurring: RecurringExpense,
    Valid(input): Valid<RecurringInput>,
) -> laravel::Result<Redirect> {
    user.authorize(RecurringExpensePolicy::update, &recurring).await?;

    let (amount, participants) = checked(&input, &household).await?;

    db::transaction(async |_| {
        update!(recurring {
            title: &input.title,
            amount,
            category: input.category,
            paid_by: input.paid_by,
            interval: input.interval,
            starts_on: input.starts_on,
            ends_on: input.ends_on,
        })
        .await?;

        recurring.participants().sync(&participants).await?;
        recurring.generate_due(today()?).await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(index, &household))
}

/// Deletes the template; the expenses created from it stay.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    household: Household,
    recurring: RecurringExpense,
) -> laravel::Result<Redirect> {
    user.authorize(RecurringExpensePolicy::delete, &recurring).await?;

    recurring.delete().await?;

    Ok(redirect!(index, &household))
}

/// Today in Switzerland: due dates are Swiss calendar days.
fn today() -> laravel::Result<civil::Date> {
    Ok(laravel::now().in_tz("Europe/Zurich")?.date())
}

/// The amount in Rappen and the participants, after checking that payer and
/// participants are members (the form offers nothing else: otherwise 422).
async fn checked(input: &RecurringInput, household: &Household) -> laravel::Result<(i64, Vec<User>)> {
    let members = household.users().get().await?;
    let is_member = |id: i64| members.iter().any(|member| member.id == id);
    if !is_member(input.paid_by) || !input.participants.iter().all(|&id| is_member(id)) {
        laravel::abort!(422);
    }

    let Ok(amount) = parse_chf(&input.amount) else {
        laravel::abort!(422);
    };
    let participants = members
        .into_iter()
        .filter(|member| input.participants.contains(&member.id))
        .collect();

    Ok((amount, participants))
}
