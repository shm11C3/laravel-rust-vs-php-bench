use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::models::{Project, Role};

use crate::support::{organization_with, outsider, project_in};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;

    app.post(format!("/projects/{}/archive", project.id))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/projects/{}/archive", project.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn leads_can_archive_their_project(app: Application) -> laravel::Result<()> {
    let (organization, lead) = organization_with(Role::Member).await?;
    let project = create!(Project::factory() { organization: &organization, lead: &lead }).await?;

    app.post(format!("/projects/{}/archive", project.id))
        .acting_as(&lead)
        .await
        .assert_redirect_to(format!("/projects/{}", project.id));

    assert!(Project::find_or_fail(project.id).await?.is_archived());

    Ok(())
}

#[laravel::test]
async fn archiving_twice_keeps_the_original_time(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let project = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;

    app.travel(1.day());

    app.post(format!("/projects/{}/archive", project.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    assert_eq!(
        Project::find_or_fail(project.id).await?.archived_at,
        project.archived_at
    );

    Ok(())
}

#[laravel::test]
async fn archived_projects_can_be_restored(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let project = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;

    app.delete(format!("/projects/{}/archive", project.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/projects/{}", project.id));

    assert!(!Project::find_or_fail(project.id).await?.is_archived());

    Ok(())
}

#[laravel::test]
async fn members_who_dont_lead_cannot_archive(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let archived = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;

    app.post(format!("/projects/{}/archive", project.id))
        .acting_as(&member)
        .await
        .assert_forbidden();
    app.delete(format!("/projects/{}/archive", archived.id))
        .acting_as(&member)
        .await
        .assert_forbidden();
    app.post(format!("/projects/{}/archive", project.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    assert!(!Project::find_or_fail(project.id).await?.is_archived());

    Ok(())
}
