use laravel::db::AnyTransaction;

/// Households share lists, notes and expenses. A user can belong to several,
/// and every feature's data belongs to exactly one household.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("households", |table| {
            table.id();
            // Used in URLs (`/sunny-house/lists`), so it never changes with the name.
            table.string("slug").length(50).unique();
            table.string("name").length(100);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("household_user", |table| {
            table.foreign_id("household_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            // `owner` or `member`; not evaluated until invitations exist.
            table.string("role").length(20).default("member");

            table.primary(["household_id", "user_id"]);
        })
        .await
}
