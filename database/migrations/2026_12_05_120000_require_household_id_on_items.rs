use laravel::db::AnyTransaction;

/// Every handler now sets the household, so the column becomes required.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Items added by the old version after the previous migration ran.
    tx.query(
        "UPDATE items
         SET household_id = (SELECT id FROM households WHERE slug = 'love-castle')
         WHERE household_id IS NULL",
    )
    .statement()
    .await?;

    tx.query("ALTER TABLE items ALTER COLUMN household_id SET NOT NULL")
        .statement()
        .await?;

    Ok(())
}
