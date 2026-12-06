use laravel::db::AnyTransaction;

/// The "Rosa" theme is now called "Fancy" (and "Hell" is the new default).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("UPDATE users SET theme = 'fancy' WHERE theme = 'rosa'")
        .statement()
        .await?;

    Ok(())
}
