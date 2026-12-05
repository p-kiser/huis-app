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
