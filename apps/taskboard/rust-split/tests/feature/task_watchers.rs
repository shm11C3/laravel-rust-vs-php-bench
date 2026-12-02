use laravel::testing::prelude::*;
use taskboard_core::models::{Project, Role, Task, Watcher};

use crate::support::{organization_with, outsider, project_with_board, task_in};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.post(format!("/tasks/{}/watcher", task.id))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/tasks/{}/watcher", task.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn viewers_can_watch_a_task_once_and_stop(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;

    for _ in 0..2 {
        app.post(format!("/tasks/{}/watcher", task.id))
            .acting_as(&guest)
            .await
            .assert_redirect_to(format!("/tasks/{}", task.id));
    }

    assert_eq!(task.watchers().filter(Watcher::user_id.eq(guest.id)).count().await?, 1);

    app.delete(format!("/tasks/{}/watcher", task.id))
        .acting_as(&guest)
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    assert_eq!(task.watchers().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn outsiders_and_archived_projects_refuse_watchers(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let task = Task::factory().create().await?;
    let archived = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let frozen = Task::factory().recycle(&archived).create().await?;

    app.post(format!("/tasks/{}/watcher", task.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();
    app.post(format!("/tasks/{}/watcher", frozen.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    Ok(())
}
