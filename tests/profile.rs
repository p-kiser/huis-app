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
