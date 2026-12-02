use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::models::{Invitation, Organization, Role, User};
use taskboard_domain::mail::VerifyEmailMail;

use crate::support::InertiaVisit;

/// Asks for a verification link as `user` and returns it.
async fn verification_link(app: &Application, user: &User) -> String {
    let mail = mail::fake();

    app.post("/email/verification-notification")
        .acting_as(user)
        .from("/profile")
        .await
        .assert_redirect_to("/profile");

    mail.queued::<VerifyEmailMail>()[0].mailable().url.clone()
}

#[laravel::test]
async fn registering_sends_a_verification_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/register")
        .inertia(json!({
            "name": "Ada",
            "email": "ada@example.com",
            "password": "secret-password",
            "password_confirmation": "secret-password",
        }))
        .await
        .assert_redirect_to("/dashboard");

    let user = User::first_where(User::email.eq("ada@example.com")).await?.unwrap();

    assert!(user.email_verified_at.is_none());
    mail.assert_queued_where::<VerifyEmailMail>(|queued| {
        let verification = queued.mailable();

        queued.has_to("ada@example.com") && verification.name == "Ada" && verification.email == "ada@example.com"
    });

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) {
    app.post("/email/verification-notification")
        .await
        .assert_redirect_to("/login");
    app.get("/email/verify/1/abc").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn unverified_users_can_ask_for_another_link(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;
    let mail = mail::fake();

    app.post("/email/verification-notification")
        .acting_as(&user)
        .from("/profile")
        .await
        .assert_redirect_to("/profile")
        .assert_session_has(
            "success",
            "A new verification link has been sent to your email address.",
        );

    mail.assert_queued_where::<VerifyEmailMail>(|queued| queued.has_to(&user.email));

    Ok(())
}

#[laravel::test]
async fn verified_users_get_no_new_link(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mail = mail::fake();

    app.post("/email/verification-notification")
        .acting_as(&user)
        .from("/dashboard")
        .await
        .assert_redirect_to("/dashboard")
        .assert_session_has("success", "Your email address is already verified.");

    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn the_link_verifies_the_address(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;
    let link = verification_link(&app, &user).await;

    app.get(&link)
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard")
        .assert_session_has("success", "Your email address is verified.");

    let verified = User::find_or_fail(user.id).await?;

    assert!(verified.email_verified_at.is_some());

    app.get(&link)
        .acting_as(&verified)
        .await
        .assert_redirect_to("/dashboard");

    assert_eq!(
        User::find_or_fail(user.id).await?.email_verified_at,
        verified.email_verified_at
    );

    Ok(())
}

#[laravel::test]
async fn altered_or_someone_elses_links_are_forbidden(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;
    let other = User::factory().unverified().create().await?;
    let link = verification_link(&app, &user).await;

    app.get(format!("{link}x")).acting_as(&user).await.assert_forbidden();
    app.get(&link).acting_as(&other).await.assert_forbidden();
    app.get(format!("/email/verify/{}/abc", user.id))
        .acting_as(&user)
        .await
        .assert_forbidden();

    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_none());

    Ok(())
}

#[laravel::test]
async fn shared_props_say_whether_the_address_is_verified(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.user.email_verified_at", json!(null));

    Ok(())
}

#[laravel::test]
async fn unverified_users_cannot_start_an_organization(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/organizations/create")
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.post("/organizations")
        .acting_as(&user)
        .inertia(json!({ "name": "" }))
        .await
        .assert_forbidden();

    assert_eq!(Organization::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn unverified_users_cannot_accept_invitations(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;
    let invitation = create!(Invitation::factory() { email: &user.email, role: Role::Member }).await?;

    app.get(format!("/invitations/{}", invitation.token))
        .acting_as(&user)
        .await
        .assert_ok();
    app.post("/invitation-acceptances")
        .acting_as(&user)
        .inertia(json!({ "token": invitation.token }))
        .await
        .assert_forbidden();
    app.post("/invitation-acceptances")
        .acting_as(&user)
        .inertia(json!({}))
        .await
        .assert_forbidden();

    assert!(Invitation::find_or_fail(invitation.id).await?.accepted_at.is_none());

    Ok(())
}
