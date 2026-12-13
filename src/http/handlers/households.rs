use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::expenses::balances::household_balances;
use crate::http::handlers::lists;
use crate::models::{Household, HouseholdPolicy, LeaveProblem, RecurringExpense, Role, User};

/// Messages are translation keys (resources/js/i18n/locales); the frontend translates them.
#[laravel::input]
#[validate(authorize(HouseholdPolicy::update, route("household")))]
pub struct HouseholdInput {
    #[validate(
        required.message("errors.household.nameRequired"),
        max_length(100).message("errors.household.nameTooLong")
    )]
    pub name: String,
}

/// The household's name, typed to confirm that everything of it may go.
#[laravel::input]
#[validate(authorize(HouseholdPolicy::delete, route("household")), form = "deleteHousehold")]
pub struct DeleteHouseholdInput {
    #[validate(required.message("errors.household.confirmName"))]
    pub name: String,
}

/// A member as the settings page shows them, with what their leaving would mean.
#[derive(Serialize)]
struct MemberRow {
    id: i64,
    name: String,
    role: Role,
    /// In Rappen; positive means the others owe them. Stays as it is when they leave.
    balance: i64,
    /// Why they can't leave (or be removed), if they can't.
    leave_problem: Option<&'static str>,
    /// Titles of the recurring expenses deleted when they leave: paid by them, or shared by nobody else.
    deleted_recurring: Vec<String>,
}

/// Start page: the list of the user's first household, alphabetically (the same order
/// as in the household switcher), so the start page doesn't change between requests.
#[laravel::auth::page(home)]
pub async fn home(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let Some(household) = user.households().query().order_by(Household::name).first().await? else {
        // A translation key, like the validation messages; the error page translates it.
        laravel::abort!(404, "errors.noHousehold");
    };

    Ok(redirect!(lists::index, &household))
}

/// The household's name and members; owners manage them here, everyone may leave.
pub async fn edit(Authenticated(user): Authenticated<User>, household: Household) -> laravel::Result<Page> {
    let members = household
        .members()
        .joined()
        .query(|members| members.order_by(User::name))
        .get()
        .await?;
    let balances = household_balances(household.id).await?;
    let recurring = household
        .recurring_expenses()
        .with(RecurringExpense::participants)
        .order_by(RecurringExpense::title)
        .get()
        .await?;

    let mut rows = Vec::with_capacity(members.len());
    for member in &members {
        rows.push(MemberRow {
            id: member.id,
            name: member.name.clone(),
            role: member.join.role,
            balance: balances.get(&member.id).copied().unwrap_or(0),
            leave_problem: household.leave_problem(member).await?.map(LeaveProblem::message),
            deleted_recurring: recurring
                .iter()
                .filter(|template| {
                    template.paid_by == member.id || template.participants.iter().all(|p| p.id == member.id)
                })
                .map(|template| template.title.clone())
                .collect(),
        });
    }

    Ok(inertia::render(
        "Households/Edit",
        props! {
            members => rows,
            is_owner => household.is_owned_by(&user).await?,
        },
    ))
}

/// Renames the household; the slug (and with it every URL) stays.
pub async fn update(mut household: Household, Valid(input): Valid<HouseholdInput>) -> laravel::Result<Redirect> {
    update!(household {
        name: input.name.trim()
    })
    .await?;

    Ok(redirect!(edit, &household).with("status", "household.renamed"))
}

/// Deletes the household with everything in it: lists, notes, expenses, memberships.
pub async fn destroy(household: Household, Valid(input): Valid<DeleteHouseholdInput>) -> laravel::Result<Redirect> {
    if input.name.trim() != household.name {
        invalid!(name => "errors.household.confirmName");
    }

    household.delete().await?;

    Ok(redirect!(home).with("status", "household.deleted"))
}
