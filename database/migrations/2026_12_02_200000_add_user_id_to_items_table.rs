use laravel::db::AnyTransaction;

/// Items without a user belong to the shared household list,
/// items with a user are that user's personal list.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("items", |table| {
            table
                .foreign_id("user_id")
                .nullable()
                .constrained()
                .cascade_on_delete();
        })
        .await
}
