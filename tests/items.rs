mod support;

use app::models::{Household, Item, User};
use laravel::model::create;
use laravel::testing::prelude::*;

use support::household_with_member;

#[laravel::test]
async fn the_home_page_redirects_to_the_households_list(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/{}/lists", household.slug));

    Ok(())
}

#[laravel::test]
async fn users_without_a_household_get_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/").acting_as(&user).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_old_list_url_redirects_home(app: Application) -> laravel::Result<()> {
    let (_, user) = household_with_member().await?;

    app.get("/items").acting_as(&user).await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) -> laravel::Result<()> {
    let household = Household::factory().create().await?;

    app.get(format!("/{}/lists", household.slug))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_add_items(app: Application) -> laravel::Result<()> {
    let household = Household::factory().create().await?;

    app.post(format!("/{}/lists", household.slug))
        .form([("name", "Milch"), ("amount", "1")])
        .await
        .assert_redirect_to("/login");

    app.assert_database_empty("items").await;

    Ok(())
}

#[laravel::test]
async fn the_list_shows_the_households_items(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;
    Item::factory()
        .count(2)
        .for_(Item::household, &household)
        .create()
        .await?;
    Item::factory().create().await?; // another household's item

    app.get(format!("/{}/lists", household.slug))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Items/Index")
        .equals("list", "household")
        .equals("household.slug", household.slug.as_str())
        .has_count("items", 2);

    Ok(())
}

#[laravel::test]
async fn every_page_knows_the_user_and_their_households(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;
    let second = Household::factory().create().await?;
    second.members().attach(&user).await?;
    Household::factory().create().await?; // not a member

    app.get(format!("/{}/lists", household.slug))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("user.email", user.email.as_str())
        .equals("household.name", household.name.as_str())
        .has_count("households", 2);

    Ok(())
}

#[laravel::test]
async fn an_item_can_be_added(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;

    app.post(format!("/{}/lists", household.slug))
        .acting_as(&user)
        .form([("name", "Milch"), ("amount", "2")])
        .await
        .assert_redirect_to(format!("/{}/lists", household.slug));

    app.assert_database_has(
        "items",
        json!({ "name": "Milch", "amount": 2, "household_id": household.id, "user_id": null }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_item_needs_a_name(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;

    app.post(format!("/{}/lists", household.slug))
        .acting_as(&user)
        .form([("name", ""), ("amount", "1")])
        .await
        .assert_invalid(&["name"]);

    app.assert_database_empty("items").await;

    Ok(())
}

#[laravel::test]
async fn the_amount_must_be_at_least_one(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;

    app.post(format!("/{}/lists", household.slug))
        .acting_as(&user)
        .form([("name", "Brot"), ("amount", "0")])
        .await
        .assert_invalid(&["amount"]);

    app.assert_database_empty("items").await;

    Ok(())
}

#[laravel::test]
async fn a_bought_item_is_removed(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;
    let item = create!(Item::factory() { household: &household }).await?;

    app.delete(format!("/{}/items/{}", household.slug, item.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/{}/lists", household.slug));

    app.assert_model_missing(&item).await;

    Ok(())
}

#[laravel::test]
async fn removing_an_unknown_item_is_not_found(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;

    app.delete(format!("/{}/items/999999", household.slug))
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

// --- Isolation between households -------------------------------------------

#[laravel::test]
async fn another_households_list_is_not_found(app: Application) -> laravel::Result<()> {
    let (_, user) = household_with_member().await?;
    let other = Household::factory().create().await?;

    app.get(format!("/{}/lists", other.slug))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.get(format!("/{}/lists/me", other.slug))
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn nothing_can_be_added_to_another_household(app: Application) -> laravel::Result<()> {
    let (_, user) = household_with_member().await?;
    let other = Household::factory().create().await?;

    app.post(format!("/{}/lists", other.slug))
        .acting_as(&user)
        .form([("name", "Milch"), ("amount", "1")])
        .await
        .assert_not_found();

    app.assert_database_empty("items").await;

    Ok(())
}

#[laravel::test]
async fn another_households_item_cannot_be_removed(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;
    let other = Household::factory().create().await?;
    let other_item = create!(Item::factory() { household: &other }).await?;

    // Through the other household's URL: not a member.
    app.delete(format!("/{}/items/{}", other.slug, other_item.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    // Through the own household's URL: the item doesn't belong to it.
    app.delete(format!("/{}/items/{}", household.slug, other_item.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.assert_model_exists(&other_item).await;

    Ok(())
}

#[laravel::test]
async fn the_start_page_opens_the_alphabetically_first_household(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    // Joined first, but later in the alphabet.
    let zebra = create!(Household::factory() { name: "Zebra", slug: "zebra" }).await?;
    let alpha = create!(Household::factory() { name: "Alpha", slug: "alpha" }).await?;
    zebra.members().attach(&user).await?;
    alpha.members().attach(&user).await?;

    app.get("/").acting_as(&user).await.assert_redirect_to("/alpha/lists");

    Ok(())
}
