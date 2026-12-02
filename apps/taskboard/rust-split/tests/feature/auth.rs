use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::models::User;

use crate::support::InertiaVisit;

#[laravel::test]
async fn the_home_page_redirects_to_the_dashboard(app: Application) {
    app.get("/").await.assert_redirect_to("/dashboard");
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ada@example.com", password: "password" }).await?;

    app.post("/login")
        .inertia(json!({ "email": "ada@example.com", "password": "password", "remember": false }))
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn wrong_passwords_are_rejected(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "ada@example.com", password: "password" }).await?;

    app.post("/login")
        .from("/login")
        .inertia(json!({ "email": "ada@example.com", "password": "wrong" }))
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logged_in_users_skip_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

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

#[laravel::test]
async fn the_register_page_renders(app: Application) {
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Register");
}

#[laravel::test]
async fn people_can_register(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .inertia(json!({
            "name": "Ada Lovelace",
            "email": "Ada@Example.com",
            "password": "secret-password",
            "password_confirmation": "secret-password",
            "timezone": "Asia/Tokyo",
        }))
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();

    app.assert_database_has(
        "users",
        json!({ "name": "Ada Lovelace", "email": "ada@example.com", "timezone": "Asia/Tokyo" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_timezone_defaults_to_utc(app: Application) {
    app.post("/register")
        .inertia(json!({
            "name": "Ada Lovelace",
            "email": "ada@example.com",
            "password": "secret-password",
            "password_confirmation": "secret-password",
            "timezone": null,
        }))
        .await
        .assert_redirect_to("/dashboard");

    app.assert_database_has("users", json!({ "email": "ada@example.com", "timezone": "UTC" }))
        .await;
}

#[laravel::test]
async fn registration_requires_valid_input(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taken@example.com" }).await?;

    app.post("/register")
        .from("/register")
        .inertia(json!({
            "name": "",
            "email": "taken@example.com",
            "password": "secret-password",
            "password_confirmation": "different",
            "timezone": "Mars/Olympus",
        }))
        .await
        .assert_redirect_back_with_errors(&["name", "email", "password", "timezone"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn shared_props_describe_the_signed_in_user(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Ada", email: "ada@example.com" }).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals(
            "auth.user",
            json!({
                "id": user.id,
                "name": "Ada",
                "email": "ada@example.com",
                "timezone": "UTC",
                "email_verified_at": user.email_verified_at,
            }),
        )
        .equals("flash.success", json!(null))
        .equals("unread_notifications", 0);

    Ok(())
}
