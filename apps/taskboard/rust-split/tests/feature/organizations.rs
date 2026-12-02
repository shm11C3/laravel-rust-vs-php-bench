use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::models::{Membership, Organization, Plan, Project, Role, Task, User};

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_in};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;

    app.get("/organizations").await.assert_redirect_to("/login");
    app.get(format!("/organizations/{}", organization.id))
        .await
        .assert_redirect_to("/login");
    app.post("/organizations")
        .inertia(json!({ "name": "Acme" }))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_index_lists_the_users_organizations_with_their_roles(app: Application) -> laravel::Result<()> {
    let (acme, user) = organization_with(Role::Admin).await?;
    Organization::factory().create().await?;

    app.get("/organizations")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Organizations/Index")
        .has_count("organizations", 1)
        .equals("organizations.0.id", acme.id)
        .equals("organizations.0.role", "admin");

    Ok(())
}

#[laravel::test]
async fn the_create_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/organizations/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Organizations/Create");

    Ok(())
}

#[laravel::test]
async fn creators_become_owners(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/organizations")
        .acting_as(&user)
        .inertia(json!({ "name": "Acme Inc", "plan": null }))
        .await;

    let organization = Organization::first_where(Organization::slug.eq("acme-inc"))
        .await?
        .unwrap();

    response
        .assert_redirect_to(format!("/organizations/{}", organization.id))
        .assert_session_has("success", "Organization created.");

    assert_eq!(organization.plan, Plan::Free);
    assert_eq!(Membership::role_in(organization.id, &user).await?, Some(Role::Owner));

    Ok(())
}

#[laravel::test]
async fn duplicate_slugs_get_a_number(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Organization::factory() { slug: "acme" }).await?;
    create!(Organization::factory() { slug: "acme-2" }).await?;

    app.post("/organizations")
        .acting_as(&user)
        .inertia(json!({ "name": "ACME", "plan": "team" }))
        .await
        .assert_redirect();

    app.assert_database_has("organizations", json!({ "slug": "acme-3", "plan": "team" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn creating_an_organization_validates_input(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/organizations")
        .acting_as(&user)
        .from("/organizations/create")
        .inertia(json!({ "name": "x".repeat(101), "plan": "enterprise" }))
        .await
        .assert_redirect_back_with_errors(&["name", "plan"]);

    app.assert_database_count("organizations", 0).await;

    Ok(())
}

#[laravel::test]
async fn members_see_visible_projects_with_open_task_counts(app: Application) -> laravel::Result<()> {
    let (organization, user) = organization_with(Role::Guest).await?;
    let project = project_in(&organization).await?;
    Task::factory().count(2).recycle(&project).create().await?;
    Task::factory().completed().recycle(&project).create().await?;
    Project::factory()
        .private()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;

    app.get(format!("/organizations/{}", organization.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Organizations/Show")
        .equals("organization.id", organization.id)
        .equals("role", "guest")
        .equals("members_count", 1)
        .has_count("projects", 1)
        .equals("projects.0.id", project.id)
        .equals("projects.0.open_tasks_count", 2);

    Ok(())
}

#[laravel::test]
async fn other_organizations_are_hidden(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let user = outsider().await?;

    app.get(format!("/organizations/{}", organization.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.put(format!("/organizations/{}", organization.id))
        .acting_as(&user)
        .inertia(json!({ "name": "Mine", "plan": "free" }))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn admins_can_open_the_edit_page(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let member = member_of(&organization, Role::Member).await?;

    app.get(format!("/organizations/{}/edit", organization.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Organizations/Edit")
        .equals("organization.id", organization.id);

    app.get(format!("/organizations/{}/edit", organization.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_update_the_organization_without_changing_its_slug(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;

    app.put(format!("/organizations/{}", organization.id))
        .acting_as(&admin)
        .inertia(json!({ "name": "Renamed", "plan": "business" }))
        .await
        .assert_redirect_to(format!("/organizations/{}", organization.id));

    let updated = Organization::find_or_fail(organization.id).await?;

    assert_eq!(updated.name, "Renamed");
    assert_eq!(updated.plan, Plan::Business);
    assert_eq!(updated.slug, organization.slug);

    Ok(())
}

#[laravel::test]
async fn members_cannot_update_the_organization(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;

    app.put(format!("/organizations/{}", organization.id))
        .acting_as(&member)
        .inertia(json!({ "name": "Renamed", "plan": "free" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn updating_requires_a_plan(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;

    app.put(format!("/organizations/{}", organization.id))
        .acting_as(&admin)
        .from(&format!("/organizations/{}/edit", organization.id))
        .inertia(json!({ "name": "", "plan": null }))
        .await
        .assert_redirect_back_with_errors(&["name", "plan"]);

    Ok(())
}

#[laravel::test]
async fn only_owners_can_delete_an_organization(app: Application) -> laravel::Result<()> {
    let (organization, owner) = organization_with(Role::Owner).await?;
    let admin = member_of(&organization, Role::Admin).await?;

    app.delete(format!("/organizations/{}", organization.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.delete(format!("/organizations/{}", organization.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/organizations");

    app.assert_model_missing(&organization).await;

    Ok(())
}
