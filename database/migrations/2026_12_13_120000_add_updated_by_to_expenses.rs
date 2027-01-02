use laravel::db::Transaction;

/// Who last changed an expense, so the list can show it: any member may record or change
/// entries that concern others.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("expenses", |table| {
            // NULL until someone changes it after recording it.
            table.foreign_id("updated_by").nullable().references("users");
            table
                .foreign(["household_id", "updated_by"])
                .references("household_user", ["household_id", "user_id"]);
        })
        .await
}
