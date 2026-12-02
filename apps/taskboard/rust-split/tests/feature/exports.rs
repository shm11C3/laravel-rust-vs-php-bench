use laravel::queue;
use laravel::testing::prelude::*;
use taskboard_core::models::{Project, Role, TaskStatus};
use taskboard_domain::jobs::ExportTasks;

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_in};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;

    app.post(format!("/projects/{}/exports", project.id))
        .inertia(json!({}))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn members_can_queue_an_export(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let queue = queue::fake();

    app.post(format!("/projects/{}/exports", project.id))
        .acting_as(&member)
        .inertia(json!({}))
        .await
        .assert_redirect_to(format!("/projects/{}/tasks", project.id));

    app.post(format!("/projects/{}/exports", project.id))
        .acting_as(&member)
        .inertia(json!({ "status": "done" }))
        .await
        .assert_redirect();

    queue.assert_pushed_times::<ExportTasks>(2);
    queue.assert_pushed_where::<ExportTasks>(|job| {
        job.project.id == project.id && job.requester.id == member.id && job.status == TaskStatus::All
    });
    queue.assert_pushed_where::<ExportTasks>(|job| job.status == TaskStatus::Done);

    Ok(())
}

#[laravel::test]
async fn statuses_must_be_known(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let from = format!("/projects/{}/tasks", project.id);
    let queue = queue::fake();

    app.post(format!("/projects/{}/exports", project.id))
        .acting_as(&member)
        .from(&from)
        .inertia(json!({ "status": "archived" }))
        .await
        .assert_redirect_back_with_errors(&["status"]);

    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test]
async fn guests_archived_projects_and_outsiders_cannot_export(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let project = project_in(&organization).await?;
    let archived = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let admin = member_of(&organization, Role::Admin).await?;
    let queue = queue::fake();

    app.post(format!("/projects/{}/exports", project.id))
        .acting_as(&guest)
        .inertia(json!({}))
        .await
        .assert_forbidden();
    app.post(format!("/projects/{}/exports", archived.id))
        .acting_as(&admin)
        .inertia(json!({}))
        .await
        .assert_forbidden();
    app.post(format!("/projects/{}/exports", project.id))
        .acting_as(&outsider().await?)
        .inertia(json!({}))
        .await
        .assert_not_found();

    queue.assert_nothing_pushed();

    Ok(())
}
