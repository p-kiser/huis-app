use laravel::db::AnyTransaction;

/// Notes (jot): colored cards shared by a household.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("notes", |table| {
            table.id();
            table.foreign_id("household_id").constrained().cascade_on_delete();
            table.string("title").length(200).default("");
            table.text("body").default("");
            // A color name, not a hex value: the theme decides the actual color.
            table.string("color").length(20).default("yellow");
            // Manual order (drag & drop later); lower comes first.
            table.integer("position").default(0);
            table.timestamps();

            table.index(["household_id", "position"]);
        })
        .await
}
