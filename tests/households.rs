use app::models::{Household, User, slug_problem};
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
    app.command("household:create \"Sunny House\" --slug sunny")
        .await
        .assert_successful();

    app.assert_database_has("households", json!({ "name": "Sunny House", "slug": "sunny" }))
        .await;
}

#[laravel::test]
async fn reserved_slugs_are_rejected(app: Application) {
    app.command("household:create Login").await.assert_failed();

    app.assert_database_empty("households").await;
}

#[laravel::test]
async fn slugs_are_unique(app: Application) -> laravel::Result<()> {
    create!(Household::factory() { slug: "sunny-house" }).await?;

    app.command("household:create \"Sunny House\"").await.assert_failed();

    app.assert_database_count("households", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_user_can_be_added_to_a_household(app: Application) -> laravel::Result<()> {
    let household = create!(Household::factory() { slug: "sunny-house" }).await?;
    let user = create!(User::factory() { email: "pascal@example.com" }).await?;

    app.command("household:add-user sunny-house Pascal@Example.com --owner")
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
    create!(Household::factory() { slug: "sunny-house" }).await?;
    create!(User::factory() { email: "pascal@example.com" }).await?;

    app.command("household:add-user sunny-house pascal@example.com")
        .await
        .assert_successful();
    app.command("household:add-user sunny-house pascal@example.com")
        .await
        .assert_failed();

    app.assert_database_count("household_user", 1).await;

    Ok(())
}

/// Household URLs start with the slug (`/sunny-house/lists`), so every other first path
/// segment, of a route or of a directory in public/ (`/icons/...`), must be a slug nobody
/// can take. A new top-level route that isn't in RESERVED_SLUGS fails here.
#[laravel::test]
async fn the_apps_own_paths_are_reserved_slugs(app: Application) {
    // The health check isn't in the route table.
    let routes = app
        .routes()
        .iter()
        .map(|route| route.uri.clone())
        .chain([app::HEALTH_CHECK.to_string()]);
    let public = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/public"))
        .expect("public/ exists")
        .map(|entry| entry.expect("readable"))
        .filter(|entry| entry.file_type().expect("readable").is_dir())
        .map(|entry| format!("/{}", entry.file_name().to_string_lossy()));

    for path in routes.chain(public) {
        let first = path.trim_start_matches('/').split('/').next().unwrap_or_default();
        // `/` itself, and the `{household}` parameter.
        if first.is_empty() || first.starts_with('{') {
            continue;
        }
        assert!(
            slug_problem(first).is_some(),
            "`{path}`: a household with the slug `{first}` would clash with it; add `{first}` to RESERVED_SLUGS"
        );
    }
}
