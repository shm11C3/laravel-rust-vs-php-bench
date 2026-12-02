use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::events::TaskCreated;
use taskboard_core::models::{Role, Task};

use crate::support::{InertiaVisit, organization_with, outsider, project_with_board, task_in};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.post(format!("/tasks/{}/subtasks", task.id))
        .inertia(json!({ "title": "Part" }))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn subtasks_join_the_end_of_their_parents_column(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let parent = task_in(&project, &columns[1]).await?;
    let events = event::fake();

    app.post(format!("/tasks/{}/subtasks", parent.id))
        .acting_as(&member)
        .inertia(json!({ "title": "Part one" }))
        .await
        .assert_redirect_to(format!("/tasks/{}", parent.id));

    let subtask = Task::query()
        .filter(Task::parent_id.eq(parent.id))
        .first_or_fail()
        .await?;

    assert_eq!(subtask.title, "Part one");
    assert_eq!(subtask.column_id, columns[1].id);
    assert_eq!(subtask.position, 1);
    assert_eq!(subtask.reporter_id, Some(member.id));
    events.assert_dispatched_where::<TaskCreated>(|event| event.task_id == subtask.id);

    app.get(format!("/tasks/{}", parent.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .has_count("subtasks", 1)
        .equals("subtasks.0.id", subtask.id)
        .equals("task.subtasks_count", 1);

    Ok(())
}

#[laravel::test]
async fn subtasks_cannot_have_subtasks(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let parent = task_in(&project, &columns[0]).await?;
    let subtask =
        create!(Task::factory() { project: &project, column: &columns[0], parent: &parent, position: 1 }).await?;
    let from = format!("/tasks/{}", subtask.id);

    app.post(format!("/tasks/{}/subtasks", subtask.id))
        .acting_as(&member)
        .from(&from)
        .inertia(json!({ "title": "Too deep" }))
        .await
        .assert_redirect_back_with_errors(&["parent"]);
    app.post(format!("/tasks/{}/subtasks", parent.id))
        .acting_as(&member)
        .from(&from)
        .inertia(json!({ "title": "x".repeat(201) }))
        .await
        .assert_redirect_back_with_errors(&["title"]);

    Ok(())
}

#[laravel::test]
async fn guests_and_outsiders_cannot_add_subtasks(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;

    app.post(format!("/tasks/{}/subtasks", task.id))
        .acting_as(&guest)
        .inertia(json!({ "title": "Part" }))
        .await
        .assert_forbidden();
    app.post(format!("/tasks/{}/subtasks", task.id))
        .acting_as(&outsider().await?)
        .inertia(json!({ "title": "Part" }))
        .await
        .assert_not_found();

    Ok(())
}
