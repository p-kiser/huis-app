mod support;

use app::expenses::money::split_equally;
use app::models::{Category, Expense, ExpenseKind, ExpensePart, Membership, User};
use laravel::model::{create, joined};
use laravel::testing::prelude::*;

use support::household_with_member;

#[laravel::test]
async fn an_expense_is_stored_with_its_parts(_app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;
    let partner = User::factory().create().await?;
    household.members().attach(&partner).await?;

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

#[laravel::test]
async fn splitting_between_nobody_is_a_server_error(_app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;
    let expense = Expense::factory()
        .for_(Expense::household, &household)
        .for_(Expense::payer, &user)
        .for_(Expense::creator, &user)
        .create()
        .await?;

    let error = expense.split_between(&[]).await.expect_err("nobody to split between");

    // A bug in the caller, not bad input: a logged 500, not a 422 for the user to fix.
    assert_eq!(error.status(), 500);
    assert!(error.to_string().contains("participant"), "{error}");

    Ok(())
}

// --- HTTP ---------------------------------------------------------------------

/// A household with two members; the first is the one acting.
async fn couple() -> laravel::Result<(app::models::Household, User, User)> {
    let (household, user) = household_with_member().await?;
    let partner = User::factory().create().await?;
    household.members().attach(&partner).await?;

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
        .for_(Expense::payer, &user)
        .for_(Expense::creator, &user)
        .create()
        .await?;
    let (other, stranger) = household_with_member().await?;
    Expense::factory()
        .for_(Expense::household, &other)
        .for_(Expense::payer, &stranger)
        .for_(Expense::creator, &stranger)
        .create()
        .await?;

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
        .assert_redirect_contains(&format!("/{}/expenses?month=", household.slug));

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
        .assert_redirect_contains(&format!("/{}/expenses?month=", household.slug));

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

// --- Edit and delete: creator or payer ----------------------------------------

fn changed(user: &User, participants: &[i64]) -> serde_json::Value {
    json!({
        "title": "Coop",
        "amount": "30",
        "spent_on": "2026-12-06",
        "category": "food.groceries",
        "paid_by": user.id,
        "participants": participants,
    })
}

#[laravel::test]
async fn the_creator_can_change_an_expense(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;
    let expense = Expense::factory()
        .for_(Expense::household, &household)
        .for_(Expense::payer, &partner)
        .for_(Expense::creator, &user)
        .create()
        .await?;

    app.put(format!("/{}/expenses/{}", household.slug, expense.id))
        .acting_as(&user)
        .json(changed(&user, &[user.id, partner.id]))
        .await
        .assert_redirect_contains(&format!("/{}/expenses?month=", household.slug));

    app.assert_database_has(
        "expenses",
        json!({ "id": expense.id, "title": "Coop", "amount": 3000, "paid_by": user.id }),
    )
    .await;
    app.assert_database_has(
        "expense_parts",
        json!({ "expense_id": expense.id, "user_id": partner.id, "amount": 1500 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_list_shows_who_recorded_and_who_changed_an_expense(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;

    // Recorded by the user, paid by the partner.
    app.post(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .json(changed(&partner, &[user.id, partner.id]))
        .await
        .assert_redirect();
    let expense = household.expenses().first().await?.expect("created");
    assert_eq!(expense.created_by, user.id);
    assert_eq!(expense.updated_by, None);

    // The payer changes it.
    app.put(format!("/{}/expenses/{}", household.slug, expense.id))
        .acting_as(&partner)
        .json(changed(&partner, &[partner.id]))
        .await
        .assert_redirect();

    app.get(format!("/{}/expenses?month=2026-12", household.slug))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("expenses.0.created_by", user.id)
        .equals("expenses.0.updated_by", partner.id);

    Ok(())
}

#[laravel::test]
async fn changing_the_participants_replaces_the_parts(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;

    app.post(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .json(changed(&user, &[user.id, partner.id]))
        .await;
    let expense = household.expenses().first().await?.expect("created");

    app.put(format!("/{}/expenses/{}", household.slug, expense.id))
        .acting_as(&user)
        .json(changed(&user, &[partner.id]))
        .await
        .assert_redirect_contains(&format!("/{}/expenses?month=", household.slug));

    app.assert_database_count("expense_parts", 1).await;
    app.assert_database_has(
        "expense_parts",
        json!({ "expense_id": expense.id, "user_id": partner.id, "amount": 3000 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_payer_can_change_and_delete_an_expense(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;
    // Recorded by the partner, paid by the user.
    let expense = Expense::factory()
        .for_(Expense::household, &household)
        .for_(Expense::payer, &user)
        .for_(Expense::creator, &partner)
        .create()
        .await?;

    app.put(format!("/{}/expenses/{}", household.slug, expense.id))
        .acting_as(&user)
        .json(changed(&user, &[user.id]))
        .await
        .assert_redirect_contains(&format!("/{}/expenses?month=", household.slug));

    app.delete(format!("/{}/expenses/{}", household.slug, expense.id))
        .acting_as(&user)
        .await
        .assert_redirect_contains(&format!("/{}/expenses?month=", household.slug));

    app.assert_model_missing(&expense).await;
    app.assert_database_empty("expense_parts").await;

    Ok(())
}

#[laravel::test]
async fn other_members_cannot_change_or_delete(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;
    // Recorded and paid by the partner.
    let expense = Expense::factory()
        .for_(Expense::household, &household)
        .for_(Expense::payer, &partner)
        .for_(Expense::creator, &partner)
        .create()
        .await?;

    app.put(format!("/{}/expenses/{}", household.slug, expense.id))
        .acting_as(&user)
        .json(changed(&user, &[user.id]))
        .await
        .assert_status(403);

    app.delete(format!("/{}/expenses/{}", household.slug, expense.id))
        .acting_as(&user)
        .await
        .assert_status(403);

    app.assert_model_exists(&expense).await;

    Ok(())
}

#[laravel::test]
async fn the_page_says_which_entries_are_editable(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;
    let mine = Expense::factory()
        .for_(Expense::household, &household)
        .for_(Expense::payer, &partner)
        .for_(Expense::creator, &user)
        .create()
        .await?;
    Expense::factory()
        .for_(Expense::household, &household)
        .for_(Expense::payer, &partner)
        .for_(Expense::creator, &partner)
        .create()
        .await?;

    app.get(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("editable", 1)
        .equals("editable.0", mine.id);

    Ok(())
}

#[laravel::test]
async fn another_households_expense_cannot_be_changed_or_deleted(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;
    let other = app::models::Household::factory().create().await?;
    other
        .all_members()
        .attach((
            &user,
            joined!(Membership {
                left_at: laravel::now()
            }),
        ))
        .await?;
    // Even recorded by the user: it belongs to a household they've left.
    let expense = Expense::factory()
        .for_(Expense::household, &other)
        .for_(Expense::payer, &user)
        .for_(Expense::creator, &user)
        .create()
        .await?;

    for slug in [&other.slug, &household.slug] {
        app.put(format!("/{}/expenses/{}", slug, expense.id))
            .acting_as(&user)
            .json(changed(&user, &[user.id]))
            .await
            .assert_not_found();

        app.delete(format!("/{}/expenses/{}", slug, expense.id))
            .acting_as(&user)
            .await
            .assert_not_found();
    }

    app.assert_model_exists(&expense).await;

    Ok(())
}

// --- Balance and settle up ----------------------------------------------------

fn transfer(from: &User, to: &User, amount: &str) -> serde_json::Value {
    json!({ "from": from.id, "to": to.id, "amount": amount, "spent_on": "2026-12-07" })
}

#[laravel::test]
async fn the_page_suggests_how_to_settle_up(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;

    app.post(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .json(changed(&user, &[user.id, partner.id]))
        .await;

    app.get(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("settlements", 1)
        .equals("settlements.0.from", partner.id)
        .equals("settlements.0.to", user.id)
        .equals("settlements.0.amount", 1500);

    Ok(())
}

#[laravel::test]
async fn a_transfer_settles_the_balance(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;

    app.post(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .json(changed(&user, &[user.id, partner.id]))
        .await;

    app.post(format!("/{}/transfers", household.slug))
        .acting_as(&partner)
        .json(transfer(&partner, &user, "15"))
        .await
        .assert_redirect_contains(&format!("/{}/expenses?month=", household.slug));

    app.assert_database_has(
        "expenses",
        json!({ "kind": "transfer", "amount": 1500, "paid_by": partner.id, "created_by": partner.id, "category": null }),
    )
    .await;

    app.get(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("settlements", 0);

    Ok(())
}

#[laravel::test]
async fn a_partial_transfer_leaves_the_rest(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;

    app.post(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .json(changed(&user, &[user.id, partner.id]))
        .await;
    app.post(format!("/{}/transfers", household.slug))
        .acting_as(&partner)
        .json(transfer(&partner, &user, "10"))
        .await;

    app.get(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("settlements", 1)
        .equals("settlements.0.amount", 500);

    Ok(())
}

#[laravel::test]
async fn a_transfer_needs_two_different_members(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;
    let stranger = User::factory().create().await?;

    for (from, to) in [(&user, &user), (&user, &stranger), (&stranger, &partner)] {
        app.post(format!("/{}/transfers", household.slug))
            .acting_as(&user)
            .json(transfer(from, to, "10"))
            .await
            .assert_status(422);
    }

    app.post(format!("/{}/transfers", household.slug))
        .acting_as(&user)
        .json(transfer(&user, &partner, "abc"))
        .await
        .assert_invalid(&["amount"]);

    app.assert_database_empty("expenses").await;

    Ok(())
}

#[laravel::test]
async fn a_transfer_can_be_changed_but_not_as_an_expense(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;

    app.post(format!("/{}/transfers", household.slug))
        .acting_as(&user)
        .json(transfer(&user, &partner, "10"))
        .await;
    let created = household.expenses().first().await?.expect("created");

    app.put(format!("/{}/transfers/{}", household.slug, created.id))
        .acting_as(&user)
        .json(transfer(&user, &partner, "12.50"))
        .await
        .assert_redirect_contains(&format!("/{}/expenses?month=", household.slug));
    app.assert_database_has("expense_parts", json!({ "user_id": partner.id, "amount": 1250 }))
        .await;
    app.assert_database_has("expenses", json!({ "id": created.id, "updated_by": user.id }))
        .await;

    // The expense route doesn't turn a transfer into an expense.
    app.put(format!("/{}/expenses/{}", household.slug, created.id))
        .acting_as(&user)
        .json(changed(&user, &[user.id, partner.id]))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn another_households_transfer_cannot_be_changed(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;
    let other = app::models::Household::factory().create().await?;
    other
        .all_members()
        .attach((
            &user,
            joined!(Membership {
                left_at: laravel::now()
            }),
        ))
        .await?;
    // Even paid by the user: it belongs to a household they've left.
    let foreign = create!(Expense::factory() {
        household: &other,
        kind: ExpenseKind::Transfer,
        payer: &user,
        creator: &user,
    })
    .await?;

    for slug in [&other.slug, &household.slug] {
        app.put(format!("/{}/transfers/{}", slug, foreign.id))
            .acting_as(&user)
            .json(transfer(&user, &partner, "1"))
            .await
            .assert_not_found();
    }

    app.assert_model_exists(&foreign).await;

    Ok(())
}

// --- One month per page ----------------------------------------------------------

#[laravel::test]
async fn the_page_shows_one_month_and_the_balance_over_all(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;

    // One in March, one in April; the user paid both, shared in two.
    for (title, day) in [("Miete März", "2026-03-01"), ("Miete April", "2026-04-01")] {
        app.post(format!("/{}/expenses", household.slug))
            .acting_as(&user)
            .json(json!({
                "title": title,
                "amount": "100",
                "spent_on": day,
                "category": "home.rent",
                "paid_by": user.id,
                "participants": [user.id, partner.id],
            }))
            .await
            .assert_redirect_contains(&format!("/{}/expenses?month={}", household.slug, &day[..7]));
    }

    app.get(format!("/{}/expenses?month=2026-03", household.slug))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("month", "2026-03")
        .equals("previous", "2026-02")
        .equals("next", "2026-04")
        .has_count("expenses", 1)
        .equals("expenses.0.title", "Miete März")
        // The balance covers both months: 2 × CHF 50.
        .equals("settlements.0.amount", 10_000);

    Ok(())
}

#[laravel::test]
async fn without_a_valid_month_the_current_one_is_shown(app: Application) -> laravel::Result<()> {
    let (household, user, _) = couple().await?;
    let current = app::expenses::month::Month::of(app::expenses::recurrence::today()?).to_string();

    for query in ["", "?month=2026-13", "?month=nonsense"] {
        app.get(format!("/{}/expenses{query}", household.slug))
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("month", current.as_str())
            // Nothing to page to after the current month.
            .equals("next", serde_json::Value::Null);
    }

    Ok(())
}

#[laravel::test]
async fn the_receiver_cannot_change_a_transfer(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;

    // Recorded and paid by the user, received by the partner.
    app.post(format!("/{}/transfers", household.slug))
        .acting_as(&user)
        .json(transfer(&user, &partner, "10"))
        .await;
    let created = household.expenses().first().await?.expect("created");

    app.put(format!("/{}/transfers/{}", household.slug, created.id))
        .acting_as(&partner)
        .json(transfer(&user, &partner, "1"))
        .await
        .assert_status(403);
    app.delete(format!("/{}/expenses/{}", household.slug, created.id))
        .acting_as(&partner)
        .await
        .assert_status(403);

    app.assert_database_has("expenses", json!({ "id": created.id, "amount": 1000 }))
        .await;

    Ok(())
}

// --- Former members -----------------------------------------------------------

#[laravel::test]
async fn former_members_stay_on_the_page_but_not_on_new_expenses(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;
    let third = User::factory().create().await?;
    household.members().attach(&third).await?;
    household.remove(&partner).await?;

    app.get(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("members", 3);

    app.post(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .json(changed(&user, &[user.id, partner.id]))
        .await
        .assert_status(422);
    app.post(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .json(changed(&partner, &[user.id]))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn an_expense_keeps_its_former_member_when_changed(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;
    app.post(format!("/{}/expenses", household.slug))
        .acting_as(&user)
        .json(changed(&user, &[user.id, partner.id]))
        .await;
    let expense = household.expenses().first().await?.expect("created");
    household.members().attach(&User::factory().create().await?).await?;
    household.remove(&partner).await?;

    app.put(format!("/{}/expenses/{}", household.slug, expense.id))
        .acting_as(&user)
        .json(json!({
            "title": "Coop",
            "amount": "50",
            "spent_on": "2026-12-06",
            "category": "food.groceries",
            "paid_by": user.id,
            "participants": [user.id, partner.id],
        }))
        .await
        .assert_redirect();

    app.assert_database_has(
        "expense_parts",
        json!({ "expense_id": expense.id, "user_id": partner.id, "amount": 2500 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_former_member_can_be_paid_back(app: Application) -> laravel::Result<()> {
    let (household, user, partner) = couple().await?;
    let third = User::factory().create().await?;
    household.members().attach(&third).await?;
    household.remove(&partner).await?;
    household.remove(&third).await?;

    app.post(format!("/{}/transfers", household.slug))
        .acting_as(&user)
        .json(transfer(&user, &partner, "10"))
        .await
        .assert_redirect();
    // Not between two former members, though.
    app.post(format!("/{}/transfers", household.slug))
        .acting_as(&user)
        .json(transfer(&third, &partner, "10"))
        .await
        .assert_status(422);

    app.assert_database_count("expenses", 1).await;

    Ok(())
}
