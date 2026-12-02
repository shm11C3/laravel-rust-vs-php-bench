use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::models::{Invitation, Organization, Role, User};
use taskboard_organizations::mail::InvitationMail;

use crate::support::{InertiaVisit, member_of, organization_with, outsider};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;

    app.get(format!("/organizations/{}/invitations", invitation.organization_id))
        .await
        .assert_redirect_to("/login");
    app.post(format!("/organizations/{}/invitations", invitation.organization_id))
        .inertia(json!({ "email": "ada@example.com", "role": "member" }))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/invitations/{}", invitation.id))
        .await
        .assert_redirect_to("/login");
    app.get(format!("/invitations/{}", invitation.token))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn admins_see_pending_invitations(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let pending = Invitation::factory()
        .for_(Invitation::organization, &organization)
        .for_(Invitation::inviter, &admin)
        .create()
        .await?;
    Invitation::factory()
        .expired()
        .for_(Invitation::organization, &organization)
        .create()
        .await?;
    Invitation::factory()
        .accepted()
        .for_(Invitation::organization, &organization)
        .create()
        .await?;

    app.get(format!("/organizations/{}/invitations", organization.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Invitations/Index")
        .has_count("invitations", 1)
        .equals("invitations.0.id", pending.id)
        .equals("invitations.0.inviter", json!({ "id": admin.id, "name": admin.name }))
        .missing("invitations.0.token");

    Ok(())
}

#[laravel::test]
async fn members_cannot_see_invitations(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;

    app.get(format!("/organizations/{}/invitations", organization.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    app.get(format!("/organizations/{}/invitations", organization.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn admins_can_invite_people_by_email(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let mail = mail::fake();

    app.post(format!("/organizations/{}/invitations", organization.id))
        .acting_as(&admin)
        .inertia(json!({ "email": "ada@example.com", "role": "member" }))
        .await
        .assert_redirect_to(format!("/organizations/{}/invitations", organization.id));

    let invitation = Invitation::first_where(Invitation::email.eq("ada@example.com"))
        .await?
        .unwrap();

    assert_eq!(invitation.role, Role::Member);
    assert_eq!(invitation.token.len(), 40);
    assert_eq!(invitation.invited_by_id, admin.id);
    assert!(invitation.expires_at > laravel::now().plus(6.days()).timestamp());

    mail.assert_queued_where::<InvitationMail>(|queued| {
        queued.has_to("ada@example.com")
            && queued
                .mailable()
                .accept_url
                .ends_with(&format!("/invitations/{}", invitation.token))
    });

    Ok(())
}

#[laravel::test]
async fn inviting_again_replaces_the_pending_invitation(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let earlier = create!(Invitation::factory() {
        organization: &organization,
        email: "Ada@Example.com",
    })
    .await?;
    let _mail = mail::fake();

    app.post(format!("/organizations/{}/invitations", organization.id))
        .acting_as(&admin)
        .inertia(json!({ "email": "ada@example.com", "role": "guest" }))
        .await
        .assert_redirect();

    app.assert_model_missing(&earlier).await;
    app.assert_database_count("invitations", 1).await;

    Ok(())
}

#[laravel::test]
async fn existing_members_cannot_be_invited(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let member = member_of(&organization, Role::Member).await?;
    let mail = mail::fake();

    app.post(format!("/organizations/{}/invitations", organization.id))
        .acting_as(&admin)
        .from(&format!("/organizations/{}/invitations", organization.id))
        .inertia(json!({ "email": member.email.to_uppercase(), "role": "member" }))
        .await
        .assert_redirect_back_with_errors(&["email"]);

    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn invitations_need_an_email_and_a_role_below_owner(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;

    app.post(format!("/organizations/{}/invitations", organization.id))
        .acting_as(&admin)
        .from(&format!("/organizations/{}/invitations", organization.id))
        .inertia(json!({ "email": "not-an-email", "role": "owner" }))
        .await
        .assert_redirect_back_with_errors(&["email", "role"]);

    Ok(())
}

#[laravel::test]
async fn members_cannot_invite(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;

    app.post(format!("/organizations/{}/invitations", organization.id))
        .acting_as(&member)
        .inertia(json!({ "email": "ada@example.com", "role": "member" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_cancel_invitations(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let invitation = Invitation::factory()
        .for_(Invitation::organization, &organization)
        .create()
        .await?;

    app.delete(format!("/invitations/{}", invitation.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/organizations/{}/invitations", organization.id));

    app.assert_model_missing(&invitation).await;

    Ok(())
}

#[laravel::test]
async fn invitations_of_other_organizations_cannot_be_cancelled(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let (organization, member) = organization_with(Role::Member).await?;
    let own = Invitation::factory()
        .for_(Invitation::organization, &organization)
        .create()
        .await?;

    app.delete(format!("/invitations/{}", invitation.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    app.delete(format!("/invitations/{}", own.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    app.assert_model_exists(&invitation).await;

    Ok(())
}

#[laravel::test]
async fn invitations_are_shown_by_token(app: Application) -> laravel::Result<()> {
    let organization = create!(Organization::factory() { name: "Acme" }).await?;
    let invitation = create!(Invitation::factory() {
        organization: &organization,
        email: "ada@example.com",
        role: Role::Guest,
    })
    .await?;
    let user = User::factory().create().await?;

    app.get(format!("/invitations/{}", invitation.token))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Invitations/Show")
        .equals("invitation.email", "ada@example.com")
        .equals("invitation.role", "guest")
        .equals(
            "invitation.organization",
            json!({ "id": organization.id, "name": "Acme" }),
        );

    app.get("/invitations/not-a-real-token")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}
