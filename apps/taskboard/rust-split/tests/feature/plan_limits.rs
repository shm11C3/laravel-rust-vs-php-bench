use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use taskboard_core::models::{Invitation, Organization, Plan, Project, Role, User};

use crate::support::{InertiaVisit, member_of, organization_with, project_in};

fn new_project(key: &str) -> serde_json::Value {
    json!({
        "key": key,
        "name": "Website",
        "description": null,
        "visibility": "organization",
        "lead_id": null,
    })
}

async fn projects_in(organization: &Organization, count: usize) -> laravel::Result<()> {
    for _ in 0..count {
        project_in(organization).await?;
    }

    Ok(())
}

async fn members_in(organization: &Organization, count: usize) -> laravel::Result<()> {
    for _ in 0..count {
        member_of(organization, Role::Member).await?;
    }

    Ok(())
}

#[laravel::test]
async fn free_organizations_stop_at_three_active_projects(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    projects_in(&organization, 2).await?;
    Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let path = format!("/organizations/{}/projects", organization.id);

    app.post(&path)
        .acting_as(&member)
        .inertia(new_project("WEB"))
        .await
        .assert_redirect();
    app.post(&path)
        .acting_as(&member)
        .from(&path)
        .inertia(new_project("APP"))
        .await
        .assert_redirect_back_with_errors(&["plan"]);

    assert_eq!(organization.projects().count().await?, 4);

    Ok(())
}

#[laravel::test]
async fn bigger_plans_allow_more_projects(app: Application) -> laravel::Result<()> {
    let (mut organization, member) = organization_with(Role::Member).await?;
    update!(organization { plan: Plan::Business }).await?;
    projects_in(&organization, 5).await?;

    app.post(format!("/organizations/{}/projects", organization.id))
        .acting_as(&member)
        .inertia(new_project("WEB"))
        .await
        .assert_redirect_to(format!(
            "/projects/{}",
            Project::first_where(Project::key.eq("WEB")).await?.or_abort(404)?.id
        ));

    Ok(())
}

#[laravel::test]
async fn restoring_a_project_counts_against_the_limit(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    projects_in(&organization, 3).await?;
    let archived = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let active = project_in(&organization).await?;
    let from = format!("/projects/{}", archived.id);

    app.delete(format!("/projects/{}/archive", archived.id))
        .acting_as(&admin)
        .from(&from)
        .await
        .assert_redirect_back_with_errors(&["plan"]);

    assert!(Project::find_or_fail(archived.id).await?.is_archived());

    // Restoring a project that isn't archived changes nothing, so the limit doesn't apply...
    app.delete(format!("/projects/{}/archive", active.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/projects/{}", active.id));

    Ok(())
}

#[laravel::test]
async fn invitations_stop_at_the_member_limit(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    members_in(&organization, 3).await?;
    create!(Invitation::factory() { organization: &organization, email: "pending@example.com" }).await?;
    create!(Invitation::factory().expired() { organization: &organization }).await?;
    create!(Invitation::factory().accepted() { organization: &organization }).await?;
    let path = format!("/organizations/{}/invitations", organization.id);
    let _mail = mail::fake();

    app.post(&path)
        .acting_as(&admin)
        .from(&path)
        .inertia(json!({ "email": "new@example.com", "role": "member" }))
        .await
        .assert_redirect_back_with_errors(&["plan"]);

    // Inviting the pending address again replaces its invitation, so it needs no new seat...
    app.post(&path)
        .acting_as(&admin)
        .inertia(json!({ "email": "PENDING@example.com", "role": "admin" }))
        .await
        .assert_redirect_to(&path);

    assert_eq!(
        organization
            .invitations()
            .filter(Invitation::accepted_at.is_null())
            .count()
            .await?,
        2
    );

    Ok(())
}

#[laravel::test]
async fn accepting_an_invitation_needs_a_free_seat(app: Application) -> laravel::Result<()> {
    let (organization, _) = organization_with(Role::Owner).await?;
    let user = create!(User::factory() { email: "joiner@example.com" }).await?;
    let invitation =
        create!(Invitation::factory() { organization: &organization, email: "Joiner@example.com" }).await?;
    members_in(&organization, 3).await?;

    // Four members and this invitation fill the five seats; accepting it keeps the count...
    app.post("/invitation-acceptances")
        .acting_as(&user)
        .inertia(json!({ "token": invitation.token }))
        .await
        .assert_redirect_to(format!("/organizations/{}", organization.id));

    let late = create!(User::factory() { email: "late@example.com" }).await?;
    let blocked = create!(Invitation::factory() { organization: &organization, email: "late@example.com" }).await?;

    app.post("/invitation-acceptances")
        .acting_as(&late)
        .from("/dashboard")
        .inertia(json!({ "token": blocked.token }))
        .await
        .assert_redirect_back_with_errors(&["token"]);

    assert_eq!(organization.memberships().count().await?, 5);

    Ok(())
}

#[laravel::test]
async fn the_organization_page_reports_plan_usage(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    projects_in(&organization, 2).await?;
    Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    members_in(&organization, 1).await?;
    create!(Invitation::factory() { organization: &organization }).await?;
    create!(Invitation::factory().expired() { organization: &organization }).await?;

    app.get(format!("/organizations/{}", organization.id))
        .acting_as(&guest)
        .await
        .assert_inertia()
        .equals(
            "usage",
            json!({ "projects": 2, "projects_limit": 3, "members": 3, "members_limit": 5 }),
        );

    Ok(())
}

#[laravel::test]
async fn unlimited_plans_report_no_limits(app: Application) -> laravel::Result<()> {
    let (mut organization, owner) = organization_with(Role::Owner).await?;
    update!(organization { plan: Plan::Business }).await?;

    app.get(format!("/organizations/{}", organization.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals(
            "usage",
            json!({ "projects": 0, "projects_limit": null, "members": 1, "members_limit": null }),
        );

    Ok(())
}

#[laravel::test]
async fn plan_errors_come_with_the_forms_other_errors(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    projects_in(&organization, 3).await?;
    members_in(&organization, 4).await?;
    let member = User::query().filter(User::id.ne(admin.id)).first_or_fail().await?;
    let projects = format!("/organizations/{}/projects", organization.id);
    let invitations = format!("/organizations/{}/invitations", organization.id);
    let _mail = mail::fake();

    app.post(&projects)
        .acting_as(&admin)
        .from(&projects)
        .inertia(new_project("lowercase-and-long"))
        .await
        .assert_redirect_back_with_errors(&["key", "plan"]);
    app.post(&invitations)
        .acting_as(&admin)
        .from(&invitations)
        .inertia(json!({ "email": member.email, "role": "member" }))
        .await
        .assert_redirect_back_with_errors(&["email", "plan"]);

    Ok(())
}

#[laravel::test]
async fn permissions_are_checked_before_plan_limits(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let member = member_of(&organization, Role::Member).await?;
    projects_in(&organization, 3).await?;

    app.post(format!("/organizations/{}/projects", organization.id))
        .acting_as(&guest)
        .inertia(new_project("WEB"))
        .await
        .assert_forbidden();
    app.post(format!("/organizations/{}/invitations", organization.id))
        .acting_as(&member)
        .inertia(json!({ "email": "", "role": "member" }))
        .await
        .assert_forbidden();

    Ok(())
}
