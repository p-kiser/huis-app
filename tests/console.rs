use app::models::{Household, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_user_can_be_created(app: Application) {
    app.command("user:create")
        .expects_question("Name", "Pascal")
        .expects_question("Email address", " Pascal@Example.com ")
        .expects_password("Password", "secret-password")
        .expects_password("Confirm password", "secret-password")
        .await
        .assert_successful();

    app.assert_database_has("users", json!({ "name": "Pascal", "email": "pascal@example.com" }))
        .await;
}

#[laravel::test]
async fn an_email_can_only_be_used_once(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "pascal@example.com" }).await?;

    app.command("user:create")
        .expects_question("Name", "Pascal")
        .expects_question("Email address", "pascal@example.com")
        .await
        .assert_failed();

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_passwords_must_match(app: Application) {
    app.command("user:create")
        .expects_question("Name", "Pascal")
        .expects_question("Email address", "pascal@example.com")
        .expects_password("Password", "secret-password")
        .expects_password("Confirm password", "something-else")
        .await
        .assert_failed();

    app.assert_database_empty("users").await;
}

#[laravel::test]
async fn a_user_can_be_created_in_a_household(app: Application) -> laravel::Result<()> {
    let household = create!(Household::factory() { slug: "sunny-house" }).await?;

    app.command("user:create --household sunny-house --owner")
        .expects_question("Name", "Pascal")
        .expects_question("Email address", "pascal@example.com")
        .expects_password("Password", "secret-password")
        .expects_password("Confirm password", "secret-password")
        .await
        .assert_successful();

    let user = User::first_where(User::email.eq("pascal@example.com"))
        .await?
        .expect("user exists");
    app.assert_database_has(
        "household_user",
        json!({ "household_id": household.id, "user_id": user.id, "role": "owner" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_unknown_household_is_rejected_before_any_question(app: Application) {
    app.command("user:create --household nowhere").await.assert_failed();

    app.assert_database_empty("users").await;
}
