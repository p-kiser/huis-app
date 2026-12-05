use laravel::db::{AnyTransaction, col};

/// Recurring expenses (rent, subscriptions): templates from which a daily task
/// creates the due expenses. Day (and month, for yearly ones) come from `starts_on`.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("recurring_expenses", |table| {
            table.id();
            table.foreign_id("household_id").constrained().cascade_on_delete();
            table.string("title").length(200);
            table.big_integer("amount");
            table.string("category").length(50);
            table.foreign_id("paid_by").references("users");
            table.foreign_id("created_by").references("users");
            // `monthly` or `yearly`.
            table.string("interval").length(20);
            // The first occurrence; later ones fall on the same day (of the same month, if yearly).
            table.date("starts_on");
            table.date("ends_on").nullable();
            // The last date expenses were created for. Only later dates are created,
            // so a generated expense that was deleted on purpose doesn't come back.
            table.date("generated_until").nullable();
            table.timestamps();

            table.check("recurring_expenses_amount_check", col("amount").ge(1));
            table.index("household_id");
        })
        .await?;

    tx.schema()
        .create("recurring_expense_participants", |table| {
            table.foreign_id("recurring_expense_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained();

            table.primary(["recurring_expense_id", "user_id"]);
        })
        .await?;

    tx.schema()
        .alter("expenses", |table| {
            // Generated expenses stay when their template is deleted.
            table
                .foreign_id("recurring_id")
                .nullable()
                .references("recurring_expenses")
                .null_on_delete();
            // A template creates at most one expense per date, even if two runs overlap.
            table.unique(["recurring_id", "spent_on"]);
        })
        .await
}
