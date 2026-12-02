use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("items", |table| {
            table.id();
            table.string("name").length(100);
            table.integer("amount").default(1);
            table.timestamps();
        })
        .await
}
