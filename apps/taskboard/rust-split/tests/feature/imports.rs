use laravel::http::client::Attachment as Upload;
use laravel::queue;
use laravel::storage;
use laravel::testing::prelude::*;
use taskboard_core::models::{Project, Role};
use taskboard_tasks::jobs::ImportTasks;

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_in};

fn csv(contents: &str, name: &str) -> Upload {
    Upload::from_data(contents.as_bytes().to_vec(), name)
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;

    app.post(format!("/projects/{}/imports", project.id))
        .attach("file", csv("title\nOne\n", "tasks.csv"))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn members_can_queue_an_import(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let disk = storage::fake("local")?;
    let queue = queue::fake();

    app.post(format!("/projects/{}/imports", project.id))
        .acting_as(&member)
        .attach("file", csv("title\nOne\n", "tasks.csv"))
        .await
        .assert_redirect_to(format!("/projects/{}/tasks", project.id));

    queue.assert_pushed_times::<ImportTasks>(1);
    queue.assert_pushed_where::<ImportTasks>(|job| {
        job.project.id == project.id && job.requester.id == member.id && job.path.starts_with("imports/")
    });

    let path = queue.pushed::<ImportTasks>()[0].path.clone();

    disk.assert_contents(&path, "title\nOne\n").await;

    Ok(())
}

#[laravel::test]
async fn text_files_are_accepted_too(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let _disk = storage::fake("local")?;
    let queue = queue::fake();

    app.post(format!("/projects/{}/imports", project.id))
        .acting_as(&member)
        .attach("file", csv("title\nOne\n", "tasks.txt"))
        .await
        .assert_redirect();

    queue.assert_pushed_times::<ImportTasks>(1);

    Ok(())
}

#[laravel::test]
async fn imports_need_a_small_csv_or_text_file(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let from = format!("/projects/{}/tasks", project.id);
    let _disk = storage::fake("local")?;
    let queue = queue::fake();

    app.post(format!("/projects/{}/imports", project.id))
        .acting_as(&member)
        .from(&from)
        .attach("file", csv("title\nOne\n", "tasks.xlsx"))
        .await
        .assert_redirect_back_with_errors(&["file"]);
    app.post(format!("/projects/{}/imports", project.id))
        .acting_as(&member)
        .from(&from)
        .attach("file", csv(&"x".repeat(2 * 1024 * 1024 + 1), "big.csv"))
        .await
        .assert_redirect_back_with_errors(&["file"]);
    app.post(format!("/projects/{}/imports", project.id))
        .acting_as(&member)
        .from(&from)
        .inertia(json!({}))
        .await
        .assert_redirect_back_with_errors(&["file"]);

    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test]
async fn guests_archived_projects_and_outsiders_cannot_import(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let admin = member_of(&organization, Role::Admin).await?;
    let project = project_in(&organization).await?;
    let archived = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let queue = queue::fake();

    app.post(format!("/projects/{}/imports", project.id))
        .acting_as(&guest)
        .attach("file", csv("title\nOne\n", "tasks.csv"))
        .await
        .assert_forbidden();
    app.post(format!("/projects/{}/imports", archived.id))
        .acting_as(&admin)
        .attach("file", csv("title\nOne\n", "tasks.csv"))
        .await
        .assert_forbidden();
    app.post(format!("/projects/{}/imports", project.id))
        .acting_as(&outsider().await?)
        .attach("file", csv("title\nOne\n", "tasks.csv"))
        .await
        .assert_not_found();

    queue.assert_nothing_pushed();

    Ok(())
}
