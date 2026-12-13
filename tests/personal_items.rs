mod support;

use app::models::{Item, User};
use laravel::model::create;
use laravel::testing::prelude::*;

use support::household_with_member;

#[laravel::test]
async fn guests_cannot_see_personal_items(app: Application) -> laravel::Result<()> {
    let (household, _) = household_with_member().await?;

    app.get(format!("/{}/lists/me", household.slug))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_household_list_hides_personal_items(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;
    create!(Item::factory() { household: &household, name: "Milch" }).await?;
    create!(Item::factory() { household: &household, name: "Socken", user_id: Some(user.id) }).await?;

    app.get(format!("/{}/lists", household.slug))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("items", 1)
        .equals("items.0.name", "Milch");

    Ok(())
}

#[laravel::test]
async fn the_personal_list_shows_only_my_items(app: Application) -> laravel::Result<()> {
    let (household, me) = household_with_member().await?;
    let someone_else = User::factory().create().await?;
    household.members().attach(&someone_else).await?;
    create!(Item::factory() { household: &household, name: "Milch" }).await?;
    create!(Item::factory() { household: &household, name: "Socken", user_id: Some(me.id) }).await?;
    create!(Item::factory() { household: &household, name: "Kaffee", user_id: Some(someone_else.id) }).await?;
    // My personal item in another household of mine.
    let (other, _) = household_with_member().await?;
    other.members().attach(&me).await?;
    create!(Item::factory() { household: &other, name: "Zahnpasta", user_id: Some(me.id) }).await?;

    app.get(format!("/{}/lists/me", household.slug))
        .acting_as(&me)
        .await
        .assert_inertia()
        .component("Items/Index")
        .equals("list", "personal")
        .has_count("items", 1)
        .equals("items.0.name", "Socken");

    Ok(())
}

#[laravel::test]
async fn a_personal_item_can_be_added(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;

    app.post(format!("/{}/lists/me", household.slug))
        .acting_as(&user)
        .form([("name", "Socken"), ("amount", "1")])
        .await
        .assert_redirect_to(format!("/{}/lists/me", household.slug));

    app.assert_database_has(
        "items",
        json!({ "name": "Socken", "household_id": household.id, "user_id": user.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn my_personal_item_can_be_removed(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;
    let item = create!(Item::factory() { household: &household, user_id: Some(user.id) }).await?;

    app.delete(format!("/{}/items/{}", household.slug, item.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/{}/lists/me", household.slug));

    app.assert_model_missing(&item).await;

    Ok(())
}

#[laravel::test]
async fn someone_elses_personal_item_is_not_found(app: Application) -> laravel::Result<()> {
    let (household, me) = household_with_member().await?;
    let someone_else = User::factory().create().await?;
    household.members().attach(&someone_else).await?;
    let item = create!(Item::factory() { household: &household, user_id: Some(someone_else.id) }).await?;

    app.delete(format!("/{}/items/{}", household.slug, item.id))
        .acting_as(&me)
        .await
        .assert_not_found();

    app.assert_model_exists(&item).await;

    Ok(())
}
