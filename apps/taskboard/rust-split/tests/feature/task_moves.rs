use laravel::event;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use taskboard_core::events::{TaskCompleted, TaskMoved, TaskReopened};
use taskboard_core::models::{Project, Role, Task};

use crate::support::{InertiaVisit, organization_with, outsider, project_with_board, task_in};

async fn order_of(column_id: i64) -> laravel::Result<Vec<i64>> {
    Task::query()
        .filter(Task::column_id.eq(column_id))
        .order_by(Task::position)
        .pluck(Task::id)
        .await
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.post(format!("/tasks/{}/move", task.id))
        .inertia(json!({ "column_id": task.column_id, "position": null }))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn moving_renumbers_both_columns(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let first = task_in(&project, &columns[0]).await?;
    let second = task_in(&project, &columns[0]).await?;
    let third = task_in(&project, &columns[0]).await?;
    let other = task_in(&project, &columns[1]).await?;
    let another = task_in(&project, &columns[1]).await?;
    let events = event::fake();

    app.post(format!("/tasks/{}/move", second.id))
        .acting_as(&member)
        .inertia(json!({ "column_id": columns[1].id, "position": 1 }))
        .await
        .assert_redirect_to(format!("/projects/{}", project.id));

    assert_eq!(order_of(columns[0].id).await?, [first.id, third.id]);
    assert_eq!(order_of(columns[1].id).await?, [other.id, second.id, another.id]);
    assert_eq!(Task::find_or_fail(third.id).await?.position, 1);
    assert_eq!(Task::find_or_fail(another.id).await?.position, 2);
    events.assert_dispatched_where::<TaskMoved>(|event| {
        event.task_id == second.id && event.from_column_id == columns[0].id && event.to_column_id == columns[1].id
    });
    events.assert_not_dispatched::<TaskCompleted>();

    Ok(())
}

#[laravel::test]
async fn moving_within_a_column_reorders_it(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let first = task_in(&project, &columns[0]).await?;
    let second = task_in(&project, &columns[0]).await?;
    let third = task_in(&project, &columns[0]).await?;
    let events = event::fake();

    app.post(format!("/tasks/{}/move", third.id))
        .acting_as(&member)
        .inertia(json!({ "column_id": columns[0].id, "position": 0 }))
        .await
        .assert_redirect();

    assert_eq!(order_of(columns[0].id).await?, [third.id, first.id, second.id]);
    events.assert_not_dispatched::<TaskMoved>();

    app.post(format!("/tasks/{}/move", third.id))
        .acting_as(&member)
        .inertia(json!({ "column_id": columns[0].id, "position": null }))
        .await
        .assert_redirect();

    assert_eq!(order_of(columns[0].id).await?, [first.id, second.id, third.id]);

    Ok(())
}

#[laravel::test]
async fn moving_into_a_done_column_completes_the_task(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[1]).await?;
    let events = event::fake();

    app.post(format!("/tasks/{}/move", task.id))
        .acting_as(&member)
        .inertia(json!({ "column_id": columns[2].id }))
        .await
        .assert_redirect();

    assert!(Task::find_or_fail(task.id).await?.completed_at.is_some());
    events.assert_dispatched_where::<TaskCompleted>(|event| event.task_id == task.id && event.user_id == member.id);

    Ok(())
}

#[laravel::test]
async fn moving_out_of_a_done_column_reopens_the_task(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = create!(Task::factory().completed() { project: &project, column: &columns[2], position: 0 }).await?;
    let events = event::fake();

    app.post(format!("/tasks/{}/move", task.id))
        .acting_as(&member)
        .inertia(json!({ "column_id": columns[0].id }))
        .await
        .assert_redirect();

    assert!(Task::find_or_fail(task.id).await?.is_open());
    events.assert_dispatched_where::<TaskReopened>(|event| event.task_id == task.id);

    Ok(())
}

#[laravel::test]
async fn full_columns_refuse_tasks_from_elsewhere(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, mut columns) = project_with_board(&organization).await?;
    update!(columns[1] { wip_limit: 1 }).await?;
    let task = task_in(&project, &columns[0]).await?;
    let occupant = task_in(&project, &columns[1]).await?;

    app.post(format!("/tasks/{}/move", task.id))
        .acting_as(&member)
        .from(&format!("/tasks/{}", task.id))
        .inertia(json!({ "column_id": columns[1].id }))
        .await
        .assert_redirect_back_with_errors(&["column_id"]);

    assert_eq!(Task::find_or_fail(task.id).await?.column_id, columns[0].id);

    app.post(format!("/tasks/{}/move", occupant.id))
        .acting_as(&member)
        .inertia(json!({ "column_id": columns[1].id, "position": 0 }))
        .await
        .assert_redirect()
        .assert_valid(&["column_id"]);

    Ok(())
}

#[laravel::test]
async fn the_destination_must_be_a_column_of_the_project(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let (_, other_columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let from = format!("/tasks/{}", task.id);

    app.post(format!("/tasks/{}/move", task.id))
        .acting_as(&member)
        .from(&from)
        .inertia(json!({ "column_id": other_columns[0].id }))
        .await
        .assert_redirect_back_with_errors(&["column_id"]);
    app.post(format!("/tasks/{}/move", task.id))
        .acting_as(&member)
        .from(&from)
        .inertia(json!({ "column_id": null, "position": -1 }))
        .await
        .assert_redirect_back_with_errors(&["column_id", "position"]);

    Ok(())
}

#[laravel::test]
async fn guests_outsiders_and_archived_projects_cannot_move_tasks(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (mut project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let body = json!({ "column_id": columns[1].id });

    app.post(format!("/tasks/{}/move", task.id))
        .acting_as(&guest)
        .inertia(body.clone())
        .await
        .assert_forbidden();
    app.post(format!("/tasks/{}/move", task.id))
        .acting_as(&outsider().await?)
        .inertia(body.clone())
        .await
        .assert_not_found();

    update!(project {
        archived_at: laravel::now()
    })
    .await?;
    let admin = crate::support::member_of(&organization, Role::Admin).await?;

    app.post(format!("/tasks/{}/move", task.id))
        .acting_as(&admin)
        .inertia(body)
        .await
        .assert_forbidden();
    assert_eq!(Project::find_or_fail(project.id).await?.id, project.id);

    Ok(())
}
