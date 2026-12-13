use laravel::db::{AnyTransaction, col};

/// Members can leave a household and users can delete their account. Neither deletes
/// rows: expenses keep pointing at former members, so balances and history stay intact.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("household_user", |table| {
            // Set when the member left or was removed; NULL for active members.
            table.timestamp("left_at").nullable();
            table.check("household_user_role_check", col("role").is_in(["owner", "member"]));
        })
        .await?;

    // Roles weren't evaluated before, so a household may have no owner. Nobody could
    // manage it then: all its members become owners.
    tx.query(
        "UPDATE household_user SET role = 'owner'
         WHERE household_id NOT IN (SELECT household_id FROM household_user WHERE role = 'owner')",
    )
    .statement()
    .await?;

    tx.schema()
        .alter("users", |table| {
            // Set when the account was deleted; the row stays, anonymized.
            table.timestamp("deleted_at").nullable();
        })
        .await
}
