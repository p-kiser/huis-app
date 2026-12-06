use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/profile").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_profile_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Profile/Edit");

    Ok(())
}

#[laravel::test]
async fn the_name_can_be_changed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/profile")
        .acting_as(&user)
        .form([("name", "  Lea  ")])
        .await
        .assert_redirect_to("/profile");

    app.assert_database_has("users", json!({ "id": user.id, "name": "Lea" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_name_is_required(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Pascal" }).await?;

    app.put("/profile")
        .acting_as(&user)
        .form([("name", "")])
        .await
        .assert_invalid(&["name"]);

    app.assert_database_has("users", json!({ "id": user.id, "name": "Pascal" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_password_can_be_changed(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "old-password" }).await?;

    app.put("/profile/password")
        .acting_as(&user)
        .form([
            ("current_password", "old-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to("/profile");

    // The new password works for logging in, the old one doesn't anymore.
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "old-password")])
        .await
        .assert_invalid(&["email"]);
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_new_password_keeps_this_device_and_logs_out_the_others(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "old-password" }).await?;
    let login = [("email", user.email.as_str()), ("password", "old-password")];

    // Two devices, each with its own session.
    let phone = app.post("/login").form(login).await;
    let laptop = app.post("/login").form(login).await;

    let changed = app
        .put("/profile/password")
        .with_cookies_from(&laptop)
        .form([
            ("current_password", "old-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await;
    changed.assert_redirect_to("/profile");

    // The laptop stays logged in, the phone is sent to the login page.
    app.get("/profile").with_cookies_from(&changed).await.assert_ok();
    app.get("/profile")
        .with_cookies_from(&phone)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_current_password_must_be_right(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "old-password" }).await?;

    app.put("/profile/password")
        .acting_as(&user)
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    Ok(())
}

#[laravel::test]
async fn the_new_password_must_be_long_enough_and_confirmed(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "old-password" }).await?;

    for (password, confirmation) in [("short", "short"), ("new-password", "other-password")] {
        app.put("/profile/password")
            .acting_as(&user)
            .form([
                ("current_password", "old-password"),
                ("password", password),
                ("password_confirmation", confirmation),
            ])
            .await
            .assert_invalid(&["password"]);
    }

    Ok(())
}

// --- Theme and language ----------------------------------------------------------

#[laravel::test]
async fn theme_and_language_are_saved_and_shared(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/profile/preferences")
        .acting_as(&user)
        .json(json!({ "theme": "dunkel" }))
        .await
        .assert_redirect();
    app.put("/profile/preferences")
        .acting_as(&user)
        .json(json!({ "locale": "apc" }))
        .await
        .assert_redirect();

    // Each request changed only its own field.
    app.assert_database_has("users", json!({ "id": user.id, "theme": "dunkel", "locale": "apc" }))
        .await;

    // `acting_as` uses the given model as it is, so load the saved state first.
    let user = User::first_where(User::id.eq(user.id)).await?.expect("user exists");
    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("user.theme", "dunkel")
        .equals("user.locale", "apc");

    Ok(())
}

#[laravel::test]
async fn unknown_themes_and_languages_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/profile/preferences")
        .acting_as(&user)
        .json(json!({ "theme": "neon", "locale": "fr-FR" }))
        .await
        .assert_invalid(&["theme", "locale"]);

    app.assert_database_has("users", json!({ "id": user.id, "theme": null, "locale": null }))
        .await;

    Ok(())
}
