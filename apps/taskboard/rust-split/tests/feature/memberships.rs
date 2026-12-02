use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::models::{Membership, Project, ProjectMember, Role};

use crate::support::{InertiaVisit, member_of, organization_with, outsider};

async fn membership_of(organization_id: i64, user_id: i64) -> laravel::Result<Membership> {
    Membership::query()
        .filter(Membership::organization_id.eq(organization_id) & Membership::user_id.eq(user_id))
        .first_or_fail()
        .await
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let (organization, user) = organization_with(Role::Member).await?;
    let membership = membership_of(organization.id, user.id).await?;

    app.get(format!("/organizations/{}/memberships", organization.id))
        .await
        .assert_redirect_to("/login");
    app.put(format!("/memberships/{}", membership.id))
        .inertia(json!({ "role": "admin" }))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/memberships/{}", membership.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn members_can_list_the_memberships(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let admin = member_of(&organization, Role::Admin).await?;

    app.get(format!("/organizations/{}/memberships", organization.id))
        .acting_as(&guest)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Memberships/Index")
        .has_count("memberships", 2)
        .equals("memberships.1.user.email", admin.email.as_str())
        .equals("memberships.1.role", "admin")
        .equals("can_manage", false);

    Ok(())
}

#[laravel::test]
async fn outsiders_cannot_list_memberships(app: Application) -> laravel::Result<()> {
    let (organization, _) = organization_with(Role::Owner).await?;

    app.get(format!("/organizations/{}/memberships", organization.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn admins_can_change_roles(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let member = member_of(&organization, Role::Member).await?;
    let membership = membership_of(organization.id, member.id).await?;

    app.put(format!("/memberships/{}", membership.id))
        .acting_as(&admin)
        .inertia(json!({ "role": "guest" }))
        .await
        .assert_redirect_to(format!("/organizations/{}/memberships", organization.id));

    assert_eq!(Membership::role_in(organization.id, &member).await?, Some(Role::Guest));

    Ok(())
}

#[laravel::test]
async fn members_cannot_change_roles(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let other = member_of(&organization, Role::Guest).await?;
    let membership = membership_of(organization.id, other.id).await?;

    app.put(format!("/memberships/{}", membership.id))
        .acting_as(&member)
        .inertia(json!({ "role": "member" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn only_owners_can_grant_or_revoke_ownership(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let owner = member_of(&organization, Role::Owner).await?;
    let member = member_of(&organization, Role::Member).await?;

    app.put(format!(
        "/memberships/{}",
        membership_of(organization.id, member.id).await?.id
    ))
    .acting_as(&admin)
    .inertia(json!({ "role": "owner" }))
    .await
    .assert_forbidden();

    app.put(format!(
        "/memberships/{}",
        membership_of(organization.id, owner.id).await?.id
    ))
    .acting_as(&admin)
    .inertia(json!({ "role": "member" }))
    .await
    .assert_forbidden();

    app.put(format!(
        "/memberships/{}",
        membership_of(organization.id, member.id).await?.id
    ))
    .acting_as(&owner)
    .inertia(json!({ "role": "owner" }))
    .await
    .assert_redirect();

    assert_eq!(Membership::owners_count(organization.id).await?, 2);

    Ok(())
}

#[laravel::test]
async fn the_last_owner_cannot_be_demoted(app: Application) -> laravel::Result<()> {
    let (organization, owner) = organization_with(Role::Owner).await?;
    let membership = membership_of(organization.id, owner.id).await?;

    app.put(format!("/memberships/{}", membership.id))
        .acting_as(&owner)
        .from(&format!("/organizations/{}/memberships", organization.id))
        .inertia(json!({ "role": "admin" }))
        .await
        .assert_redirect_back_with_errors(&["role"]);

    assert_eq!(Membership::role_in(organization.id, &owner).await?, Some(Role::Owner));

    Ok(())
}

#[laravel::test]
async fn roles_must_be_valid(app: Application) -> laravel::Result<()> {
    let (organization, owner) = organization_with(Role::Owner).await?;
    let member = member_of(&organization, Role::Member).await?;
    let membership = membership_of(organization.id, member.id).await?;

    app.put(format!("/memberships/{}", membership.id))
        .acting_as(&owner)
        .from(&format!("/organizations/{}/memberships", organization.id))
        .inertia(json!({ "role": "superuser" }))
        .await
        .assert_redirect_back_with_errors(&["role"]);

    Ok(())
}

#[laravel::test]
async fn admins_can_remove_members_and_their_project_access(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let member = member_of(&organization, Role::Member).await?;
    let membership = membership_of(organization.id, member.id).await?;
    let project = Project::factory()
        .private()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    create!(ProjectMember {
        project: &project,
        user: &member
    })
    .await?;

    app.delete(format!("/memberships/{}", membership.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/organizations/{}/memberships", organization.id));

    app.assert_model_missing(&membership).await;
    app.assert_database_missing("project_members", json!({ "user_id": member.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn members_can_leave_on_their_own(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    member_of(&organization, Role::Owner).await?;
    let membership = membership_of(organization.id, member.id).await?;

    app.delete(format!("/memberships/{}", membership.id))
        .acting_as(&member)
        .await
        .assert_redirect_to("/organizations");

    app.assert_model_missing(&membership).await;

    Ok(())
}

#[laravel::test]
async fn members_cannot_remove_others(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let other = member_of(&organization, Role::Member).await?;
    let membership = membership_of(organization.id, other.id).await?;

    app.delete(format!("/memberships/{}", membership.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    app.delete(format!("/memberships/{}", membership.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn admins_cannot_remove_owners(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let owner = member_of(&organization, Role::Owner).await?;
    let membership = membership_of(organization.id, owner.id).await?;

    app.delete(format!("/memberships/{}", membership.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_last_owner_cannot_leave(app: Application) -> laravel::Result<()> {
    let (organization, owner) = organization_with(Role::Owner).await?;
    let membership = membership_of(organization.id, owner.id).await?;

    app.delete(format!("/memberships/{}", membership.id))
        .acting_as(&owner)
        .from(&format!("/organizations/{}/memberships", organization.id))
        .await
        .assert_redirect_back_with_errors(&["membership"]);

    app.assert_model_exists(&membership).await;

    Ok(())
}
