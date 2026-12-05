use laravel::db::{AnyTransaction, col};

/// Expenses (Splitwise-like): who paid how much, and how it is split.
/// Amounts are integers in Rappen, never floats.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("expenses", |table| {
            table.id();
            table.foreign_id("household_id").constrained().cascade_on_delete();
            // `expense` or `transfer` (a settle-up payment from one member to another).
            table.string("kind").length(20).default("expense");
            table.string("title").length(200);
            table.big_integer("amount");
            // Only CHF for now; stored so other currencies need no data migration later.
            table.string("currency").length(3).default("CHF");
            table.date("spent_on");
            // `group.category`, e.g. `food.groceries`; NULL for transfers.
            table.string("category").length(50).nullable();
            table.foreign_id("paid_by").references("users");
            table.foreign_id("created_by").references("users");
            table.timestamps();

            table.check("expenses_amount_check", col("amount").ge(1));
            // The list and the reports read a household's expenses by date.
            table.index(["household_id", "spent_on"]);
        })
        .await?;

    // Each participant's share. Always filled (also for equal splits), so balances
    // and reports are plain sums; the parts of an expense add up to its amount.
    tx.schema()
        .create("expense_parts", |table| {
            table.foreign_id("expense_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained();
            table.big_integer("amount");

            table.primary(["expense_id", "user_id"]);
            // 0 is possible: 1 Rappen split between two people.
            table.check("expense_parts_amount_check", col("amount").ge(0));
        })
        .await
}
