use laravel::db::AnyTransaction;

/// Every item belongs to a household. Existing data moves into "Love Castle":
/// the household is created if there are users but no such household yet,
/// every existing user becomes an owner, and every item is assigned to it.
///
/// The column stays nullable here so the running app keeps working; a later
/// migration makes it NOT NULL once every handler sets it.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("items", |table| {
            table
                .foreign_id("household_id")
                .nullable()
                .constrained()
                .cascade_on_delete();

            // Every list query filters by household, then by user (NULL = household list).
            table.index(["household_id", "user_id"]);
        })
        .await?;

    // Fresh databases (tests, new installs) have no users, so nothing happens there.
    // ON CONFLICT reuses a "love-castle" that was already created by hand.
    tx.query(
        "INSERT INTO households (slug, name, created_at, updated_at)
         SELECT 'love-castle', 'Love Castle', now(), now()
         WHERE EXISTS (SELECT 1 FROM users)
         ON CONFLICT (slug) DO NOTHING",
    )
    .statement()
    .await?;

    tx.query(
        "INSERT INTO household_user (household_id, user_id, role)
         SELECT households.id, users.id, 'owner'
         FROM households CROSS JOIN users
         WHERE households.slug = 'love-castle'
         ON CONFLICT DO NOTHING",
    )
    .statement()
    .await?;

    tx.query(
        "UPDATE items
         SET household_id = (SELECT id FROM households WHERE slug = 'love-castle')
         WHERE household_id IS NULL",
    )
    .statement()
    .await?;

    Ok(())
}
