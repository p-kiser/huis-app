mod support;

use app::models::{Household, Note};
use laravel::model::create;
use laravel::testing::prelude::*;

use support::household_with_member;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) -> laravel::Result<()> {
    let household = Household::factory().create().await?;

    app.get(format!("/{}/notes", household.slug))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_page_shows_the_households_notes(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;
    Note::factory()
        .count(2)
        .for_(Note::household, &household)
        .create()
        .await?;
    Note::factory().create().await?; // another household's note

    app.get(format!("/{}/notes", household.slug))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Notes/Index")
        .has_count("notes", 2);

    Ok(())
}

#[laravel::test]
async fn a_note_can_be_added(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;

    app.post(format!("/{}/notes", household.slug))
        .acting_as(&user)
        .form([("title", "Ferien"), ("body", "Pass erneuern"), ("color", "pink")])
        .await
        .assert_redirect_to(format!("/{}/notes", household.slug));

    app.assert_database_has(
        "notes",
        json!({ "household_id": household.id, "title": "Ferien", "body": "Pass erneuern", "color": "pink" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_unknown_color_is_rejected(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;

    app.post(format!("/{}/notes", household.slug))
        .acting_as(&user)
        .form([("title", "Ferien"), ("body", ""), ("color", "rainbow")])
        .await
        .assert_invalid(&["color"]);

    app.assert_database_empty("notes").await;

    Ok(())
}

#[laravel::test]
async fn a_note_can_be_changed(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;
    let note = create!(Note::factory() { household: &household, title: "Alt" }).await?;

    app.put(format!("/{}/notes/{}", household.slug, note.id))
        .acting_as(&user)
        .form([("title", "Neu"), ("body", "Text"), ("color", "blue")])
        .await
        .assert_redirect_to(format!("/{}/notes", household.slug));

    app.assert_database_has(
        "notes",
        json!({ "id": note.id, "title": "Neu", "body": "Text", "color": "blue" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_note_can_be_deleted(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;
    let note = create!(Note::factory() { household: &household }).await?;

    app.delete(format!("/{}/notes/{}", household.slug, note.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/{}/notes", household.slug));

    app.assert_model_missing(&note).await;

    Ok(())
}

// --- Isolation between households -------------------------------------------

#[laravel::test]
async fn another_households_notes_are_not_found(app: Application) -> laravel::Result<()> {
    let (_, user) = household_with_member().await?;
    let other = Household::factory().create().await?;

    app.get(format!("/{}/notes", other.slug))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.post(format!("/{}/notes", other.slug))
        .acting_as(&user)
        .form([("title", "x"), ("body", ""), ("color", "yellow")])
        .await
        .assert_not_found();

    app.assert_database_empty("notes").await;

    Ok(())
}

#[laravel::test]
async fn another_households_note_cannot_be_changed_or_deleted(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;
    let other = Household::factory().create().await?;
    let note = create!(Note::factory() { household: &other, title: "Geheim" }).await?;

    for slug in [&other.slug, &household.slug] {
        app.put(format!("/{}/notes/{}", slug, note.id))
            .acting_as(&user)
            .form([("title", "Gehackt"), ("body", ""), ("color", "yellow")])
            .await
            .assert_not_found();

        app.delete(format!("/{}/notes/{}", slug, note.id))
            .acting_as(&user)
            .await
            .assert_not_found();
    }

    app.assert_database_has("notes", json!({ "id": note.id, "title": "Geheim" }))
        .await;

    Ok(())
}
