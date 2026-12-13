//! The database itself refuses data that names someone outside the household,
//! whatever code path writes it.

mod support;

use app::models::{Expense, ExpensePart, Household, Item, Membership, RecurringExpense, User};
use laravel::model::{create, joined};
use laravel::testing::prelude::*;

use support::household_with_member;

/// A household, one of its members, and someone from another household.
async fn household_and_outsider() -> laravel::Result<(Household, User, User)> {
    let (household, member) = household_with_member().await?;
    let (_, outsider) = household_with_member().await?;

    Ok((household, member, outsider))
}

fn assert_refused<T: std::fmt::Debug>(result: laravel::Result<T>) {
    let error = result.expect_err("the database refuses it");
    let message = error.to_string();
    assert!(
        message.contains("violates foreign key") || message.contains("is not a member"),
        "{message}"
    );
}

#[laravel::test]
async fn an_expense_is_paid_and_recorded_by_members(_app: Application) -> laravel::Result<()> {
    let (household, member, outsider) = household_and_outsider().await?;

    assert_refused(create!(Expense::factory() { household: &household, payer: &outsider, creator: &member }).await);
    assert_refused(create!(Expense::factory() { household: &household, payer: &member, creator: &outsider }).await);

    Ok(())
}

#[laravel::test]
async fn an_expense_is_shared_by_members(_app: Application) -> laravel::Result<()> {
    let (household, member, outsider) = household_and_outsider().await?;
    let expense = create!(Expense::factory() { household: &household, payer: &member, creator: &member }).await?;

    assert_refused(
        expense
            .participants()
            .attach((&outsider, joined!(ExpensePart { amount: expense.amount })))
            .await,
    );

    Ok(())
}

#[laravel::test]
async fn a_template_is_paid_and_shared_by_members(_app: Application) -> laravel::Result<()> {
    let (household, member, outsider) = household_and_outsider().await?;

    assert_refused(
        create!(RecurringExpense::factory() { household: &household, payer: &outsider, creator: &member }).await,
    );
    let template =
        create!(RecurringExpense::factory() { household: &household, payer: &member, creator: &member }).await?;
    assert_refused(template.participants().attach(&outsider).await);

    Ok(())
}

#[laravel::test]
async fn personal_items_belong_to_members(_app: Application) -> laravel::Result<()> {
    let (household, _, outsider) = household_and_outsider().await?;

    assert_refused(create!(Item::factory() { household: &household, user_id: Some(outsider.id) }).await);

    Ok(())
}

#[laravel::test]
async fn former_members_stay_on_expenses(_app: Application) -> laravel::Result<()> {
    let (household, member) = household_with_member().await?;
    let former = User::factory().create().await?;
    household
        .all_members()
        .attach((
            &former,
            joined!(Membership {
                left_at: laravel::now()
            }),
        ))
        .await?;

    let expense = create!(Expense::factory() { household: &household, payer: &former, creator: &member }).await?;
    expense
        .participants()
        .attach((&former, joined!(ExpensePart { amount: expense.amount })))
        .await?;

    Ok(())
}

#[laravel::test]
async fn a_household_is_deleted_with_its_expenses(app: Application) -> laravel::Result<()> {
    let (household, member) = household_with_member().await?;
    let expense = create!(Expense::factory() { household: &household, payer: &member, creator: &member }).await?;
    expense.split_between(std::slice::from_ref(&member)).await?;
    let template =
        create!(RecurringExpense::factory() { household: &household, payer: &member, creator: &member }).await?;
    template.participants().attach(&member).await?;
    let item = create!(Item::factory() { household: &household, user_id: Some(member.id) }).await?;

    household.delete().await?;

    app.assert_model_missing(&expense).await;
    app.assert_model_missing(&template).await;
    app.assert_model_missing(&item).await;
    app.assert_database_empty("expense_parts").await;

    Ok(())
}
