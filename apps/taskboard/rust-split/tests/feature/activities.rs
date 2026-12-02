use laravel::model::{create, update};
use laravel::testing::prelude::*;
use taskboard_core::models::{Activity, ActivityKind, Project, Role};

use crate::support::{organization_with, outsider, project_in, project_with_board, task_in};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;

    app.get(format!("/projects/{}/activities", project.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn hidden_projects_are_not_found(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let private = Project::factory()
        .private()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let open = project_in(&organization).await?;

    app.get(format!("/projects/{}/activities", private.id))
        .acting_as(&member)
        .await
        .assert_not_found();
    app.get(format!("/projects/{}/activities", open.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_log_shows_the_newest_entries_first(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let (other, _) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let mut older = Activity::record(&project, task.id, guest.id, ActivityKind::TaskCreated, json!({})).await?;
    let newer = Activity::record(
        &project,
        task.id,
        guest.id,
        ActivityKind::TaskMoved,
        json!({ "from_column": columns[0].id, "to_column": columns[1].id }),
    )
    .await?;
    create!(Activity::factory() { organization: &organization, project: &other, user: &guest }).await?;

    update!(older {
        created_at: laravel::now().minus(1.hours())
    })
    .await?;

    app.get(format!("/projects/{}/activities", project.id))
        .acting_as(&guest)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Activities/Index")
        .equals("project.id", project.id)
        .has_count("activities.data", 2)
        .equals("activities.per_page", 30)
        .first("activities.data", |entry| {
            entry
                .equals("id", newer.id)
                .equals("kind", "task_moved")
                .equals("properties.to_column", columns[1].id)
                .equals("user", json!({ "id": guest.id, "name": guest.name }))
                .equals(
                    "task",
                    json!({ "id": task.id, "key": task.key(&project), "title": task.title }),
                )
                .has("created_at")
                .etc()
        })
        .equals("activities.data.1.id", older.id);

    Ok(())
}
