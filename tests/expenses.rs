mod support;

use app::models::{Category, Expense, ExpensePart, User};
use app::money::split_equally;
use laravel::model::joined;
use laravel::testing::prelude::*;

use support::household_with_member;

#[laravel::test]
async fn an_expense_is_stored_with_its_parts(_app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;
    let partner = User::factory().create().await?;
    household.users().attach(&partner).await?;

    let expense = Expense::factory()
        .for_(Expense::household, &household)
        .for_(Expense::payer, &user)
        .for_(Expense::creator, &user)
        .create()
        .await?;

    for (user_id, amount) in split_equally(expense.amount, &[user.id, partner.id], user.id).unwrap() {
        let participant = if user_id == user.id { &user } else { &partner };
        expense
            .participants()
            .attach((participant, joined!(ExpensePart { amount })))
            .await?;
    }

    let stored = household.expenses().get().await?;
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].category, Some(Category::FoodGroceries));
    assert_eq!(stored[0].currency, "CHF");

    let participants = expense.participants().get().await?;
    assert_eq!(participants.len(), 2);

    Ok(())
}

// --- HTTP ---------------------------------------------------------------------

/// A household with two members; the first is the one acting.
async fn couple() -> laravel::Result<(app::models::Household, User, User)> {
    let (household, user) = household_with_member().await?;
    let partner = User::factory().create().await?;
    household.users().attach(&partner).await?;

    Ok((household, user, partner))
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) -> laravel::Result<()> {
    let household = app::models::Household::factory().create().await?;

    app.get(format!("/{}/expenses", household.slug))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_page_shows_the_households_expenses_and_members(app: Application) -> laravel::Result<()> {
    let (household, user, _) = couple().await?;
    Expense::factory()
        .count(2)
        .for_(Expense::household, &household)
        .create()
        .await?;
    Expense::factory().create().await?; // another household's expense

    app.get(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Expenses/Index")
        .has_count("expenses", 2)
        .has_count("members", 2);

    Ok(())
}

#[laravel::test]
async fn an_expense_is_split_between_the_participants(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;

    app.post(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .json(json!({
            "title": "Migros",
            "amount": "12,05",
            "spent_on": "2026-12-05",
            "category": "food.groceries",
            "paid_by": user.id,
            "participants": [user.id, partner.id],
        }))
        .await
        .assert_redirect_to(format!("/{}/expenses", household.slug));

    app.assert_database_has(
        "expenses",
        json!({
            "household_id": household.id,
            "kind": "expense",
            "title": "Migros",
            "amount": 1205,
            "category": "food.groceries",
            "paid_by": user.id,
            "created_by": user.id,
        }),
    )
    .await;
    // The odd Rappen goes to the payer.
    app.assert_database_has("expense_parts", json!({ "user_id": user.id, "amount": 603 }))
        .await;
    app.assert_database_has("expense_parts", json!({ "user_id": partner.id, "amount": 602 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_single_participant_owes_everything(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;

    app.post(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .json(json!({
            "title": "Konzert",
            "amount": "89",
            "spent_on": "2026-12-05",
            "category": "leisure.going_out",
            "paid_by": user.id,
            "participants": [partner.id],
        }))
        .await
        .assert_redirect_to(format!("/{}/expenses", household.slug));

    app.assert_database_count("expense_parts", 1).await;
    app.assert_database_has("expense_parts", json!({ "user_id": partner.id, "amount": 8900 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn invalid_input_is_rejected(app: Application) -> laravel::Result<()> {
    let (household, user, _) = couple().await?;

    app.post(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .json(json!({
            "title": "",
            "amount": "12.345",
            "spent_on": "2026-02-30",
            "category": "food.caviar",
            "paid_by": user.id,
            "participants": [],
        }))
        .await
        .assert_invalid(&["title", "amount", "spent_on", "category", "participants"]);

    app.assert_database_empty("expenses").await;

    Ok(())
}

#[laravel::test]
async fn outsiders_cannot_pay_or_share(app: Application) -> laravel::Result<()> {
    let (household, user, _) = couple().await?;
    let stranger = User::factory().create().await?;

    for (paid_by, participants) in [(stranger.id, vec![user.id]), (user.id, vec![user.id, stranger.id])] {
        app.post(format!("/{}/expenses", household.slug))
            .acting_as(&user)
            .json(json!({
                "title": "Trick",
                "amount": "10",
                "spent_on": "2026-12-05",
                "category": "general.other",
                "paid_by": paid_by,
                "participants": participants,
            }))
            .await
            .assert_status(422);
    }

    app.assert_database_empty("expenses").await;

    Ok(())
}

#[laravel::test]
async fn another_households_expenses_are_not_found(app: Application) -> laravel::Result<()> {
    let (_, user) = household_with_member().await?;
    let other = app::models::Household::factory().create().await?;

    app.get(format!("/{}/expenses", other.slug))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.post(format!("/{}/expenses", other.slug))
        .acting_as(&user)
        .json(json!({
            "title": "x",
            "amount": "1",
            "spent_on": "2026-12-05",
            "category": "general.other",
            "paid_by": user.id,
            "participants": [user.id],
        }))
        .await
        .assert_not_found();

    app.assert_database_empty("expenses").await;

    Ok(())
}
