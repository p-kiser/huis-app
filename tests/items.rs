use app::models::Item;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_redirects_to_the_list(app: Application) {
    app.get("/").await.assert_redirect_to("/items");
}

#[laravel::test]
async fn the_list_shows_every_item(app: Application) -> laravel::Result<()> {
    Item::factory().count(2).create().await?;

    app.get("/items")
        .await
        .assert_inertia()
        .component("Items/Index")
        .has_count("items", 2);

    Ok(())
}

#[laravel::test]
async fn an_item_can_be_added(app: Application) {
    app.post("/items")
        .form([("name", "Milch"), ("amount", "2")])
        .await
        .assert_redirect_to("/items");

    app.assert_database_has("items", json!({ "name": "Milch", "amount": 2 }))
        .await;
}

#[laravel::test]
async fn an_item_needs_a_name(app: Application) {
    app.post("/items")
        .form([("name", ""), ("amount", "1")])
        .await
        .assert_invalid(&["name"]);

    app.assert_database_empty("items").await;
}

#[laravel::test]
async fn the_amount_must_be_at_least_one(app: Application) {
    app.post("/items")
        .form([("name", "Brot"), ("amount", "0")])
        .await
        .assert_invalid(&["amount"]);

    app.assert_database_empty("items").await;
}

#[laravel::test]
async fn a_bought_item_is_removed(app: Application) -> laravel::Result<()> {
    let item = Item::factory().create().await?;

    app.delete(format!("/items/{}", item.id))
        .await
        .assert_redirect_to("/items");

    app.assert_model_missing(&item).await;

    Ok(())
}

#[laravel::test]
async fn removing_an_unknown_item_is_not_found(app: Application) {
    app.delete("/items/999999").await.assert_not_found();
}
