use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login").await.assert_inertia().component("Auth/Login");
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logins_are_throttled_after_five_failures(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await;
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_status(429)
        .assert_guest();

    Ok(())
}

/// A wrong password for `user`, each time from another IP address.
async fn wrong_passwords_from_many_ips(app: &Application, user: &User, count: u8) {
    for i in 0..count {
        app.post("/login")
            .with_ip([203, 0, 113, i])
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_invalid(&["email"]);
    }
}

fn log_in(app: &Application, user: &User, last_ip_byte: u8) -> laravel::testing::TestRequest {
    app.post("/login")
        .with_ip([198, 51, 100, last_ip_byte])
        .form([("email", user.email.as_str()), ("password", "password")])
}

#[laravel::test]
async fn switching_ip_addresses_buys_no_extra_guesses(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let other = create!(User::factory() { password: "password" }).await?;

    // 10 guesses from 10 addresses: none of them reaches the per-address limit.
    wrong_passwords_from_many_ips(&app, &user, 10).await;

    // The account is blocked for every address, even with the right password ...
    log_in(&app, &user, 1).await.assert_status(429).assert_guest();
    // ... but only this account.
    log_in(&app, &other, 1).await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn a_blocked_account_gets_an_attempt_back_every_90_seconds(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    wrong_passwords_from_many_ips(&app, &user, 10).await;
    log_in(&app, &user, 1).await.assert_status(429);

    app.travel(80.seconds());
    log_in(&app, &user, 1).await.assert_status(429);

    app.travel(15.seconds());

    log_in(&app, &user, 1)
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_successful_login_resets_the_count(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    wrong_passwords_from_many_ips(&app, &user, 9).await;
    log_in(&app, &user, 1).await.assert_redirect_to("/");
    app.post("/logout").acting_as(&user).await;

    // Without the reset, the second of these would already be blocked.
    wrong_passwords_from_many_ips(&app, &user, 9).await;
    log_in(&app, &user, 2).await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn logged_in_users_skip_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login").acting_as(&user).await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}
