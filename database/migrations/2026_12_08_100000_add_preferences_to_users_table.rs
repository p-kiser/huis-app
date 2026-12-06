use laravel::db::AnyTransaction;

/// Theme and language per user, so they follow the user to every device.
/// NULL means "not chosen yet": the browser's own choice (or detection) stays.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            // `hell`, `fancy` or `dunkel` (formerly also `rosa`) (resources/js/lib/theme.ts).
            table.string("theme").length(20).nullable();
            // `de-CH`, `en-US`, `sq-XK` or `apc` (resources/js/i18n/index.ts).
            table.string("locale").length(10).nullable();
        })
        .await
}
