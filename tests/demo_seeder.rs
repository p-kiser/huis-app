//! The demo data (`make demo`) still fits the schema, and the app shows it.

use app::models::{Household, User};
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_demo_household_is_seeded(app: Application) -> laravel::Result<()> {
    app.seed(seeders::demo).await;

    let household = Household::first_where(Household::slug.eq("demo"))
        .await?
        .expect("seeded");
    assert_eq!(household.members().count().await?, 2);
    // Ten expenses, a transfer and the template's first one at least.
    assert!(household.expenses().count().await? >= 12);

    let bud = User::first_where(User::email.eq("bud.spencer@huis.lu"))
        .await?
        .expect("seeded");
    app.get("/demo/lists")
        .acting_as(&bud)
        .await
        .assert_inertia()
        .has_count("items", 4);

    Ok(())
}
