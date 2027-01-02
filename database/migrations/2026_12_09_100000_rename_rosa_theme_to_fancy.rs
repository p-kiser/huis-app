use laravel::db::Transaction;

/// The "Rosa" theme is now called "Fancy" (and "Hell" is the new default).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("UPDATE users SET theme = 'fancy' WHERE theme = 'rosa'")
        .statement()
        .await?;

    Ok(())
}
