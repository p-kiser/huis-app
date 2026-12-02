use app::models::{Item, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_see_personal_items(app: Application) {
    app.get("/items/personal").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_household_list_hides_personal_items(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Item::factory() { name: "Milch" }).await?;
    create!(Item::factory() { name: "Socken", user_id: Some(user.id) }).await?;

    app.get("/items")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("items", 1)
        .equals("items.0.name", "Milch");

    Ok(())
}

#[laravel::test]
async fn the_personal_list_shows_only_my_items(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let someone_else = User::factory().create().await?;
    create!(Item::factory() { name: "Milch" }).await?;
    create!(Item::factory() { name: "Socken", user_id: Some(me.id) }).await?;
    create!(Item::factory() { name: "Kaffee", user_id: Some(someone_else.id) }).await?;

    app.get("/items/personal")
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
    let user = User::factory().create().await?;

    app.post("/items/personal")
        .acting_as(&user)
        .form([("name", "Socken"), ("amount", "1")])
        .await
        .assert_redirect_to("/items/personal");

    app.assert_database_has("items", json!({ "name": "Socken", "user_id": user.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn my_personal_item_can_be_removed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let item = create!(Item::factory() { user_id: Some(user.id) }).await?;

    app.delete(format!("/items/{}", item.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/items/personal");

    app.assert_model_missing(&item).await;

    Ok(())
}

#[laravel::test]
async fn someone_elses_personal_item_is_not_found(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let someone_else = User::factory().create().await?;
    let item = create!(Item::factory() { user_id: Some(someone_else.id) }).await?;

    app.delete(format!("/items/{}", item.id))
        .acting_as(&me)
        .await
        .assert_not_found();

    app.assert_model_exists(&item).await;

    Ok(())
}
