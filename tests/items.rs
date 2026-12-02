use app::models::{Item, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_redirects_to_the_list(app: Application) {
    app.get("/").await.assert_redirect_to("/items");
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/items").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn guests_cannot_add_items(app: Application) {
    app.post("/items")
        .form([("name", "Milch"), ("amount", "1")])
        .await
        .assert_redirect_to("/login");

    app.assert_database_empty("items").await;
}

#[laravel::test]
async fn the_list_shows_every_item(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Item::factory().count(2).create().await?;

    app.get("/items")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Items/Index")
        .equals("list", "household")
        .has_count("items", 2);

    Ok(())
}

#[laravel::test]
async fn an_item_can_be_added(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/items")
        .acting_as(&user)
        .form([("name", "Milch"), ("amount", "2")])
        .await
        .assert_redirect_to("/items");

    app.assert_database_has("items", json!({ "name": "Milch", "amount": 2 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn an_item_needs_a_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/items")
        .acting_as(&user)
        .form([("name", ""), ("amount", "1")])
        .await
        .assert_invalid(&["name"]);

    app.assert_database_empty("items").await;

    Ok(())
}

#[laravel::test]
async fn the_amount_must_be_at_least_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/items")
        .acting_as(&user)
        .form([("name", "Brot"), ("amount", "0")])
        .await
        .assert_invalid(&["amount"]);

    app.assert_database_empty("items").await;

    Ok(())
}

#[laravel::test]
async fn a_bought_item_is_removed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let item = Item::factory().create().await?;

    app.delete(format!("/items/{}", item.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/items");

    app.assert_model_missing(&item).await;

    Ok(())
}

#[laravel::test]
async fn removing_an_unknown_item_is_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/items/999999")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}
