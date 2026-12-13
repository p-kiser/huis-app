mod support;

use app::models::{Expense, Household, Membership, RecurringExpense, User};
use laravel::model::{create, joined};
use laravel::testing::prelude::*;
use laravel::time::{ToSpan, civil};

use support::household_with_member;

/// Today in Switzerland, as the app computes due dates.
fn today() -> laravel::Result<civil::Date> {
    Ok(laravel::now().in_tz("Europe/Zurich")?.date())
}

/// The first of the month two months ago: due three times up to today
/// (then, a month later, and the first of this month).
fn two_months_ago() -> laravel::Result<civil::Date> {
    Ok(today()?.first_of_month().saturating_sub(2.months()))
}

async fn couple() -> laravel::Result<(Household, User, User)> {
    let (household, user) = household_with_member().await?;
    let partner = User::factory().create().await?;
    household.members().attach(&partner).await?;

    Ok((household, user, partner))
}

fn rent(payer: &User, participants: &[i64], starts_on: civil::Date) -> serde_json::Value {
    json!({
        "title": "Miete",
        "amount": "2000",
        "category": "home.rent",
        "paid_by": payer.id,
        "participants": participants,
        "interval": "monthly",
        "starts_on": starts_on.to_string(),
        "ends_on": null,
    })
}

#[laravel::test]
async fn the_page_lists_the_households_templates(app: Application) -> laravel::Result<()> {
    let (household, user, _) = couple().await?;
    RecurringExpense::factory()
        .for_(RecurringExpense::household, &household)
        .for_(RecurringExpense::payer, &user)
        .for_(RecurringExpense::creator, &user)
        .create()
        .await?;
    let (other, stranger) = household_with_member().await?;
    create!(RecurringExpense::factory() {
        household: &other,
        payer: &stranger,
        creator: &stranger,
    })
    .await?;

    app.get(format!("/{}/expenses/recurring", household.slug))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Expenses/Recurring")
        .has_count("recurring", 1);

    Ok(())
}

#[laravel::test]
async fn a_new_template_creates_the_due_expenses_right_away(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;

    app.post(format!("/{}/expenses/recurring", household.slug))
        .acting_as(&user)
        .json(rent(&user, &[user.id, partner.id], two_months_ago()?))
        .await
        .assert_redirect_to(format!("/{}/expenses/recurring", household.slug));

    let template = household.recurring_expenses().first().await?.expect("created");
    assert_eq!(template.generated_until, Some(today()?.first_of_month()));

    app.assert_database_count("expenses", 3).await;
    app.assert_database_has(
        "expenses",
        json!({
            "recurring_id": template.id,
            "spent_on": two_months_ago()?.to_string(),
            "amount": 200_000,
            "category": "home.rent",
            "paid_by": user.id,
            "created_by": user.id,
        }),
    )
    .await;
    // Three expenses, each split in two.
    app.assert_database_count("expense_parts", 6).await;
    app.assert_database_has("expense_parts", json!({ "user_id": partner.id, "amount": 100_000 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_command_catches_up_and_runs_twice_safely(app: Application) -> laravel::Result<()> {
    let (household, user, _) = couple().await?;
    // Generated up to two months ago; the last two runs were missed.
    let template = create!(RecurringExpense::factory() {
        household: &household,
        payer: &user,
        creator: &user,
        starts_on: two_months_ago()?,
        generated_until: Some(two_months_ago()?),
    })
    .await?;
    template.participants().attach(&user).await?;

    app.command("expenses:recurring").await.assert_successful();
    app.assert_database_count("expenses", 2).await;

    app.command("expenses:recurring").await.assert_successful();
    app.assert_database_count("expenses", 2).await;

    Ok(())
}

#[laravel::test]
async fn a_deleted_generated_expense_stays_deleted(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;

    app.post(format!("/{}/expenses/recurring", household.slug))
        .acting_as(&user)
        .json(rent(&user, &[user.id, partner.id], two_months_ago()?))
        .await;
    let expense = household.expenses().first().await?.expect("generated");

    app.delete(format!("/{}/expenses/{}", household.slug, expense.id))
        .acting_as(&user)
        .await;
    app.command("expenses:recurring").await.assert_successful();

    app.assert_database_count("expenses", 2).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_template_keeps_its_expenses(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;

    app.post(format!("/{}/expenses/recurring", household.slug))
        .acting_as(&user)
        .json(rent(&user, &[user.id, partner.id], two_months_ago()?))
        .await;
    let template = household.recurring_expenses().first().await?.expect("created");

    app.delete(format!("/{}/expenses/recurring/{}", household.slug, template.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/{}/expenses/recurring", household.slug));

    app.assert_model_missing(&template).await;
    app.assert_database_count("expenses", 3).await;
    // No longer linked to the deleted template (ON DELETE SET NULL).
    app.assert_database_has("expenses", json!({ "title": "Miete", "recurring_id": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_end_must_not_be_before_the_start(app: Application) -> laravel::Result<()> {
    let (household, user, _) = couple().await?;
    let mut input = rent(&user, &[user.id], today()?);
    input["ends_on"] = json!(today()?.saturating_sub(1.day()).to_string());

    app.post(format!("/{}/expenses/recurring", household.slug))
        .acting_as(&user)
        .json(input)
        .await
        .assert_invalid(&["ends_on"]);

    app.assert_database_empty("recurring_expenses").await;

    Ok(())
}

#[laravel::test]
async fn only_creator_or_payer_can_change_a_template(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;
    let template = create!(RecurringExpense::factory() {
        household: &household,
        payer: &partner,
        creator: &partner,
    })
    .await?;

    app.put(format!("/{}/expenses/recurring/{}", household.slug, template.id))
        .acting_as(&user)
        .json(rent(&user, &[user.id], today()?))
        .await
        .assert_status(403);

    app.delete(format!("/{}/expenses/recurring/{}", household.slug, template.id))
        .acting_as(&user)
        .await
        .assert_status(403);

    app.assert_model_exists(&template).await;

    Ok(())
}

#[laravel::test]
async fn another_households_templates_are_not_found(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;
    // A household the user has left: their template there stays, out of reach.
    let other = Household::factory().create().await?;
    other
        .all_members()
        .attach((
            &user,
            joined!(Membership {
                left_at: laravel::now()
            }),
        ))
        .await?;
    let template = create!(RecurringExpense::factory() {
        household: &other,
        payer: &user,
        creator: &user,
    })
    .await?;

    app.get(format!("/{}/expenses/recurring", other.slug))
        .acting_as(&user)
        .await
        .assert_not_found();

    for slug in [&other.slug, &household.slug] {
        app.put(format!("/{}/expenses/recurring/{}", slug, template.id))
            .acting_as(&user)
            .json(rent(&user, &[user.id], today()?))
            .await
            .assert_not_found();

        app.delete(format!("/{}/expenses/recurring/{}", slug, template.id))
            .acting_as(&user)
            .await
            .assert_not_found();
    }

    app.assert_model_exists(&template).await;

    Ok(())
}

#[laravel::test]
async fn a_start_date_long_ago_creates_at_most_a_year(app: Application) -> laravel::Result<()> {
    let (household, user, _) = couple().await?;
    // A typo: three years back instead of this year.
    let long_ago = today()?.first_of_month().saturating_sub(3.years());

    app.post(format!("/{}/expenses/recurring", household.slug))
        .acting_as(&user)
        .json(rent(&user, &[user.id], long_ago))
        .await
        .assert_redirect_to(format!("/{}/expenses/recurring", household.slug));

    // The first of each month within the last year: 12, or 13 when today is the 1st.
    let created = household.expenses().get().await?.len();
    assert!((12..=13).contains(&created), "{created} expenses created");

    Ok(())
}

#[laravel::test]
async fn a_failing_template_does_not_stop_the_others(app: Application) -> laravel::Result<()> {
    let (household, user, _) = couple().await?;

    // Template A can't create its first expense: one already exists for that date
    // (unique recurring_id + spent_on), so its run fails.
    let broken = create!(RecurringExpense::factory() {
        household: &household,
        payer: &user,
        creator: &user,
        starts_on: two_months_ago()?,
    })
    .await?;
    broken.participants().attach(&user).await?;
    create!(Expense::factory() {
        household: &household,
        payer: &user,
        creator: &user,
        spent_on: two_months_ago()?,
        recurring_id: Some(broken.id),
    })
    .await?;

    // Template B is fine.
    let working = create!(RecurringExpense::factory() {
        household: &household,
        payer: &user,
        creator: &user,
        starts_on: two_months_ago()?,
    })
    .await?;
    working.participants().attach(&user).await?;

    app.command("expenses:recurring").await.assert_failed();

    // A created nothing (its transaction rolled back), B its three.
    app.assert_database_count("expenses", 4).await;
    app.assert_database_has(
        "recurring_expenses",
        json!({ "id": broken.id, "generated_until": null }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn changing_a_template_only_affects_future_expenses(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;

    app.post(format!("/{}/expenses/recurring", household.slug))
        .acting_as(&user)
        .json(rent(&user, &[user.id, partner.id], two_months_ago()?))
        .await;
    let template = household.recurring_expenses().first().await?.expect("created");

    // The rent goes up.
    let mut changed = rent(&user, &[user.id, partner.id], two_months_ago()?);
    changed["amount"] = json!("2100");
    app.put(format!("/{}/expenses/recurring/{}", household.slug, template.id))
        .acting_as(&user)
        .json(changed)
        .await
        .assert_redirect_to(format!("/{}/expenses/recurring", household.slug));

    app.assert_database_has("recurring_expenses", json!({ "id": template.id, "amount": 210_000 }))
        .await;
    // The three expenses already created keep the old amount, and none are added.
    app.assert_database_count("expenses", 3).await;
    app.assert_database_has("expenses", json!({ "recurring_id": template.id, "amount": 200_000 }))
        .await;

    Ok(())
}
