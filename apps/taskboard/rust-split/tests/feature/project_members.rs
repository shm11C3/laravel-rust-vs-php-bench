use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::models::{Project, ProjectMember, Role, User};

use crate::support::{InertiaVisit, member_of, organization_with, outsider};

async fn private_project(organization: &taskboard_core::models::Organization) -> laravel::Result<Project> {
    Project::factory()
        .private()
        .for_(Project::organization, organization)
        .create()
        .await
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let member = ProjectMember::factory().create().await?;

    app.get(format!("/projects/{}/members", member.project_id))
        .await
        .assert_redirect_to("/login");
    app.post(format!("/projects/{}/members", member.project_id))
        .inertia(json!({ "user_id": member.user_id }))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/project-members/{}", member.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn viewers_see_members_and_candidates(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let joined = member_of(&organization, Role::Member).await?;
    let candidate = member_of(&organization, Role::Guest).await?;
    let project = private_project(&organization).await?;
    let membership = create!(ProjectMember {
        project: &project,
        user: &joined
    })
    .await?;

    app.get(format!("/projects/{}/members", project.id))
        .acting_as(&joined)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ProjectMembers/Index")
        .equals("project.id", project.id)
        .equals(
            "members",
            json!([{
                "id": membership.id,
                "user": { "id": joined.id, "name": joined.name, "email": joined.email },
            }]),
        )
        .has_count("candidates", 2)
        .contains("candidates", json!({ "id": candidate.id, "name": candidate.name }))
        .contains("candidates", json!({ "id": admin.id, "name": admin.name }));

    Ok(())
}

#[laravel::test]
async fn people_who_cannot_see_the_project_cannot_list_its_members(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = private_project(&organization).await?;

    app.get(format!("/projects/{}/members", project.id))
        .acting_as(&member)
        .await
        .assert_not_found();
    app.get(format!("/projects/{}/members", project.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn managers_can_add_organization_members(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let member = member_of(&organization, Role::Member).await?;
    let project = private_project(&organization).await?;

    app.post(format!("/projects/{}/members", project.id))
        .acting_as(&admin)
        .inertia(json!({ "user_id": member.id }))
        .await
        .assert_redirect_to(format!("/projects/{}/members", project.id));

    app.assert_database_has(
        "project_members",
        json!({ "project_id": project.id, "user_id": member.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn only_new_organization_members_can_be_added(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let joined = member_of(&organization, Role::Member).await?;
    let stranger = User::factory().create().await?;
    let project = private_project(&organization).await?;
    create!(ProjectMember {
        project: &project,
        user: &joined
    })
    .await?;

    for user_id in [json!(joined.id), json!(stranger.id), json!(null)] {
        app.post(format!("/projects/{}/members", project.id))
            .acting_as(&admin)
            .from(&format!("/projects/{}/members", project.id))
            .inertia(json!({ "user_id": user_id }))
            .await
            .assert_redirect_back_with_errors(&["user_id"]);
    }

    app.assert_database_count("project_members", 1).await;

    Ok(())
}

#[laravel::test]
async fn members_who_dont_lead_cannot_add_members(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let other = member_of(&organization, Role::Member).await?;
    let project = Project::factory()
        .for_(Project::organization, &organization)
        .create()
        .await?;

    app.post(format!("/projects/{}/members", project.id))
        .acting_as(&member)
        .inertia(json!({ "user_id": other.id }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn archived_projects_refuse_new_members(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let member = member_of(&organization, Role::Member).await?;
    let project = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;

    app.post(format!("/projects/{}/members", project.id))
        .acting_as(&admin)
        .inertia(json!({ "user_id": member.id }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn managers_can_remove_members(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let joined = member_of(&organization, Role::Member).await?;
    let project = private_project(&organization).await?;
    let membership = create!(ProjectMember {
        project: &project,
        user: &joined
    })
    .await?;

    app.delete(format!("/project-members/{}", membership.id))
        .acting_as(&joined)
        .await
        .assert_forbidden();

    app.delete(format!("/project-members/{}", membership.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    app.delete(format!("/project-members/{}", membership.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/projects/{}/members", project.id));

    app.assert_model_missing(&membership).await;

    Ok(())
}
