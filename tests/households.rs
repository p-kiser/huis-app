use app::models::{Household, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_household_gets_a_slug_from_its_name(app: Application) {
    app.command("household:create \"Hüsli Bärn\"").await.assert_successful();

    app.assert_database_has("households", json!({ "name": "Hüsli Bärn", "slug": "huesli-baern" }))
        .await;
}

#[laravel::test]
async fn the_slug_can_be_set_by_hand(app: Application) {
    app.command("household:create \"Love Castle\" --slug castle")
        .await
        .assert_successful();

    app.assert_database_has("households", json!({ "name": "Love Castle", "slug": "castle" }))
        .await;
}

#[laravel::test]
async fn reserved_slugs_are_rejected(app: Application) {
    app.command("household:create Login").await.assert_failed();

    app.assert_database_empty("households").await;
}

#[laravel::test]
async fn slugs_are_unique(app: Application) -> laravel::Result<()> {
    create!(Household::factory() { slug: "love-castle" }).await?;

    app.command("household:create \"Love Castle\"").await.assert_failed();

    app.assert_database_count("households", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_user_can_be_added_to_a_household(app: Application) -> laravel::Result<()> {
    let household = create!(Household::factory() { slug: "love-castle" }).await?;
    let user = create!(User::factory() { email: "pascal@example.com" }).await?;

    app.command("household:add-user love-castle Pascal@Example.com --owner")
        .await
        .assert_successful();

    app.assert_database_has(
        "household_user",
        json!({ "household_id": household.id, "user_id": user.id, "role": "owner" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_user_is_only_added_once(app: Application) -> laravel::Result<()> {
    create!(Household::factory() { slug: "love-castle" }).await?;
    create!(User::factory() { email: "pascal@example.com" }).await?;

    app.command("household:add-user love-castle pascal@example.com")
        .await
        .assert_successful();
    app.command("household:add-user love-castle pascal@example.com")
        .await
        .assert_failed();

    app.assert_database_count("household_user", 1).await;

    Ok(())
}
