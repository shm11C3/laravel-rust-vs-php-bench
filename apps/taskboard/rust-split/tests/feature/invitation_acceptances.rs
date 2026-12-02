use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::events::MemberJoined;
use taskboard_core::models::{Invitation, Membership, Organization, Role, User};

use crate::support::{InertiaVisit, member_of};

async fn invitation_for(user: &User) -> laravel::Result<Invitation> {
    create!(Invitation::factory() { email: user.email.to_uppercase(), role: Role::Admin }).await
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) {
    app.post("/invitation-acceptances")
        .inertia(json!({ "token": "anything" }))
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn accepting_an_invitation_joins_the_organization(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let invitation = invitation_for(&user).await?;
    let events = event::fake();

    app.post("/invitation-acceptances")
        .acting_as(&user)
        .inertia(json!({ "token": invitation.token }))
        .await
        .assert_redirect_to(format!("/organizations/{}", invitation.organization_id));

    assert_eq!(
        Membership::role_in(invitation.organization_id, &user).await?,
        Some(Role::Admin)
    );
    assert!(Invitation::find_or_fail(invitation.id).await?.accepted_at.is_some());

    events.assert_dispatched_where::<MemberJoined>(|joined| {
        joined.organization_id == invitation.organization_id && joined.user_id == user.id
    });

    Ok(())
}

#[laravel::test]
async fn a_token_is_required(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/invitation-acceptances")
        .acting_as(&user)
        .from("/dashboard")
        .inertia(json!({ "token": null }))
        .await
        .assert_redirect_back_with_errors(&["token"]);

    Ok(())
}

#[laravel::test]
async fn unusable_invitations_are_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let expired = Invitation::factory().expired().create().email(&user.email).await?;
    let accepted = Invitation::factory().accepted().create().email(&user.email).await?;
    let someone_else = Invitation::factory().create().await?;

    for token in ["missing-token", &expired.token, &accepted.token, &someone_else.token] {
        app.post("/invitation-acceptances")
            .acting_as(&user)
            .from("/dashboard")
            .inertia(json!({ "token": token }))
            .await
            .assert_redirect_back_with_errors(&["token"]);
    }

    app.assert_database_count("memberships", 0).await;

    Ok(())
}

#[laravel::test]
async fn existing_members_cannot_accept_again(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = member_of(&organization, Role::Guest).await?;
    let invitation = create!(Invitation::factory() { organization: &organization, email: &user.email }).await?;

    app.post("/invitation-acceptances")
        .acting_as(&user)
        .from("/dashboard")
        .inertia(json!({ "token": invitation.token }))
        .await
        .assert_redirect_back_with_errors(&["token"]);

    assert_eq!(Membership::role_in(organization.id, &user).await?, Some(Role::Guest));

    Ok(())
}
