use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::models::User;
use taskboard_domain::mail::PasswordResetMail;

use crate::support::InertiaVisit;

/// Asks for a reset link for `email` and returns the token from the email it queued.
async fn reset_token(app: &Application, email: &str) -> String {
    let mail = mail::fake();

    app.post("/forgot-password")
        .inertia(json!({ "email": email }))
        .await
        .assert_redirect_to("/forgot-password");

    let queued = mail.queued::<PasswordResetMail>();
    let url = &queued[0].mailable().url;
    let token = url
        .split("/reset-password/")
        .nth(1)
        .and_then(|rest| rest.split('?').next());

    token.unwrap_or_default().to_owned()
}

#[laravel::test]
async fn the_password_pages_are_for_guests(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/forgot-password")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/ForgotPassword");
    app.get("/forgot-password")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");
    app.get("/reset-password/abc")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");
    app.post("/reset-password")
        .acting_as(&user)
        .inertia(json!({}))
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn a_reset_link_is_emailed_to_the_account(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Ada", email: "ada@example.com" }).await?;
    let mail = mail::fake();

    app.post("/forgot-password")
        .inertia(json!({ "email": "Ada@Example.com" }))
        .await
        .assert_redirect_to("/forgot-password")
        .assert_session_has(
            "success",
            "If that address has an account, we have emailed a password reset link.",
        );

    mail.assert_queued_where::<PasswordResetMail>(|queued| {
        let reset = queued.mailable();

        queued.has_to(&user.email)
            && reset.name == "Ada"
            && reset.minutes == 60
            && reset.url.contains("/reset-password/")
            && reset.url.ends_with("?email=ada%40example.com")
    });

    Ok(())
}

#[laravel::test]
async fn unknown_addresses_get_the_same_answer_and_no_email(app: Application) {
    let mail = mail::fake();

    app.post("/forgot-password")
        .inertia(json!({ "email": "nobody@example.com" }))
        .await
        .assert_redirect_to("/forgot-password")
        .assert_session_has(
            "success",
            "If that address has an account, we have emailed a password reset link.",
        );

    mail.assert_nothing_sent();
}

#[laravel::test]
async fn reset_links_need_an_email_address(app: Application) {
    app.post("/forgot-password")
        .from("/forgot-password")
        .inertia(json!({ "email": "not-an-email" }))
        .await
        .assert_redirect_back_with_errors(&["email"]);
}

#[laravel::test]
async fn the_reset_page_carries_the_token_and_email(app: Application) {
    app.get("/reset-password/abc123?email=ada%40example.com")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/ResetPassword")
        .equals("token", "abc123")
        .equals("email", "ada@example.com");

    app.get("/reset-password/abc123")
        .await
        .assert_inertia()
        .equals("email", "");
}

#[laravel::test]
async fn the_emailed_token_resets_the_password_once(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ada@example.com" }).await?;
    let token = reset_token(&app, &user.email).await;
    let reset = json!({
        "token": token,
        "email": "ada@example.com",
        "password": "new-password",
        "password_confirmation": "new-password",
    });

    app.post("/reset-password")
        .inertia(reset.clone())
        .await
        .assert_redirect_to("/login")
        .assert_session_has("success", "Your password has been reset.")
        .assert_guest();

    app.post("/login")
        .inertia(json!({ "email": "ada@example.com", "password": "new-password" }))
        .await
        .assert_authenticated_as(&user);

    app.post("/reset-password")
        .from("/reset-password/x")
        .inertia(reset)
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn wrong_tokens_and_addresses_are_refused(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ada@example.com" }).await?;
    let other = create!(User::factory() { email: "bob@example.com" }).await?;
    let token = reset_token(&app, &user.email).await;

    for (token, email) in [("wrong", user.email.as_str()), (token.as_str(), other.email.as_str())] {
        app.post("/reset-password")
            .from("/reset-password/x")
            .inertia(json!({
                "token": token,
                "email": email,
                "password": "new-password",
                "password_confirmation": "new-password",
            }))
            .await
            .assert_redirect_back_with_errors(&["email"]);
    }

    Ok(())
}

#[laravel::test]
async fn new_passwords_must_be_confirmed_and_long_enough(app: Application) {
    app.post("/reset-password")
        .from("/reset-password/x")
        .inertia(json!({
            "token": "",
            "email": "ada@example.com",
            "password": "short",
            "password_confirmation": "other",
        }))
        .await
        .assert_redirect_back_with_errors(&["token", "password"]);
}
