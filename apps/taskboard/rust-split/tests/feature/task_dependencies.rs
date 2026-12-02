use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::events::TaskCreated;
use taskboard_core::models::{ActionType, AutomationRule, Column, Role, RuleAction, Task, TaskDependency, Trigger};
use taskboard_listeners::listeners::automation;

use crate::support::{InertiaVisit, organization_with, outsider, project_in, project_with_board, task_in};

fn created_by(task: &Task, user_id: i64) -> TaskCreated {
    TaskCreated {
        task_id: task.id,
        project_id: task.project_id,
        user_id,
    }
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let dependency = TaskDependency::factory().create().await?;

    app.post(format!("/tasks/{}/dependencies", dependency.task_id))
        .inertia(json!({ "blocked_by_id": dependency.blocked_by_id }))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/task-dependencies/{}", dependency.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn members_can_make_a_task_wait_for_another(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let blocker = create!(Task::factory().completed() { project: &project, column: &columns[2], position: 0 }).await?;

    app.post(format!("/tasks/{}/dependencies", task.id))
        .acting_as(&member)
        .inertia(json!({ "blocked_by_id": blocker.id }))
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    let dependency = TaskDependency::first_where(TaskDependency::task_id.eq(task.id))
        .await?
        .or_abort(404)?;

    assert_eq!(dependency.blocked_by_id, blocker.id);

    Ok(())
}

#[laravel::test]
async fn blockers_must_be_other_tasks_of_the_project_without_cycles(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let other = project_in(&organization).await?;
    let foreign =
        create!(Task::factory() { project: &other, column: Column::factory().recycle(&other), position: 0 }).await?;
    let first = task_in(&project, &columns[0]).await?;
    let second = task_in(&project, &columns[0]).await?;
    let third = task_in(&project, &columns[0]).await?;
    create!(TaskDependency {
        task: &second,
        blocked_by_id: first.id
    })
    .await?;
    create!(TaskDependency {
        task: &third,
        blocked_by_id: second.id
    })
    .await?;
    let from = format!("/tasks/{}", first.id);

    for blocked_by_id in [
        json!(null),
        json!("soon"),
        json!(foreign.id),
        json!(first.id),
        json!(third.id),
    ] {
        app.post(format!("/tasks/{}/dependencies", first.id))
            .acting_as(&member)
            .from(&from)
            .inertia(json!({ "blocked_by_id": blocked_by_id }))
            .await
            .assert_redirect_back_with_errors(&["blocked_by_id"]);
    }

    app.post(format!("/tasks/{}/dependencies", second.id))
        .acting_as(&member)
        .from(&from)
        .inertia(json!({ "blocked_by_id": first.id }))
        .await
        .assert_redirect_back_with_errors(&["blocked_by_id"]);

    assert_eq!(TaskDependency::query().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn guests_archived_projects_and_outsiders_cannot_change_dependencies(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let blocker = task_in(&project, &columns[0]).await?;
    let dependency = create!(TaskDependency {
        task: &task,
        blocked_by_id: blocker.id
    })
    .await?;

    app.post(format!("/tasks/{}/dependencies", blocker.id))
        .acting_as(&guest)
        .inertia(json!({ "blocked_by_id": task.id }))
        .await
        .assert_forbidden();
    app.delete(format!("/task-dependencies/{}", dependency.id))
        .acting_as(&guest)
        .await
        .assert_forbidden();
    app.delete(format!("/task-dependencies/{}", dependency.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    assert_eq!(TaskDependency::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn removing_a_dependency_returns_to_the_blocked_task(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let blocker = task_in(&project, &columns[0]).await?;
    let dependency = create!(TaskDependency {
        task: &task,
        blocked_by_id: blocker.id
    })
    .await?;

    app.delete(format!("/task-dependencies/{}", dependency.id))
        .acting_as(&member)
        .from(&format!("/tasks/{}", blocker.id))
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    assert_eq!(TaskDependency::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_task_page_lists_both_sides_of_its_dependencies(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task =
        create!(Task::factory() { project: &project, column: &columns[0], position: 0, title: "Middle" }).await?;
    let blocker =
        create!(Task::factory().completed() { project: &project, column: &columns[2], position: 0, title: "First" })
            .await?;
    let waiting =
        create!(Task::factory() { project: &project, column: &columns[0], position: 1, title: "Last" }).await?;
    let upstream = create!(TaskDependency {
        task: &task,
        blocked_by_id: blocker.id
    })
    .await?;
    let downstream = create!(TaskDependency {
        task: &waiting,
        blocked_by_id: task.id
    })
    .await?;

    app.get(format!("/tasks/{}", task.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .has_count("blocked_by", 1)
        .equals("blocked_by.0.id", upstream.id)
        .equals("blocked_by.0.task.id", blocker.id)
        .equals("blocked_by.0.task.key", blocker.key(&project))
        .equals("blocked_by.0.task.title", "First")
        .satisfies("blocked_by.0.task.completed_at", |at: Option<String>| at.is_some())
        .has_count("blocking", 1)
        .equals("blocking.0.id", downstream.id)
        .equals("blocking.0.task.id", waiting.id)
        .equals("blocking.0.task.completed_at", json!(null));

    Ok(())
}

#[laravel::test]
async fn open_blockers_keep_a_task_from_being_completed(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let blocker = task_in(&project, &columns[0]).await?;
    create!(TaskDependency {
        task: &task,
        blocked_by_id: blocker.id
    })
    .await?;
    let from = format!("/tasks/{}", task.id);

    app.post(format!("/tasks/{}/completion", task.id))
        .acting_as(&member)
        .from(&from)
        .await
        .assert_redirect_back_with_errors(&["task"]);
    app.post(format!("/tasks/{}/move", task.id))
        .acting_as(&member)
        .from(&from)
        .inertia(json!({ "column_id": columns[2].id }))
        .await
        .assert_redirect_back_with_errors(&["column_id"]);

    let task = Task::find_or_fail(task.id).await?;

    assert!(task.is_open());
    assert_eq!(task.column_id, columns[0].id);

    app.post(format!("/tasks/{}/move", task.id))
        .acting_as(&member)
        .inertia(json!({ "column_id": columns[1].id }))
        .await
        .assert_redirect();

    assert_eq!(Task::find_or_fail(task.id).await?.column_id, columns[1].id);

    Ok(())
}

#[laravel::test]
async fn finished_blockers_no_longer_hold_a_task_back(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let blocker = create!(Task::factory().completed() { project: &project, column: &columns[2], position: 0 }).await?;
    create!(TaskDependency {
        task: &task,
        blocked_by_id: blocker.id
    })
    .await?;

    app.post(format!("/tasks/{}/completion", task.id))
        .acting_as(&member)
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    assert!(Task::find_or_fail(task.id).await?.completed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn completed_tasks_with_open_blockers_are_left_alone(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = create!(Task::factory().completed() { project: &project, column: &columns[2], position: 0 }).await?;
    let blocker = task_in(&project, &columns[0]).await?;
    create!(TaskDependency {
        task: &task,
        blocked_by_id: blocker.id
    })
    .await?;

    app.post(format!("/tasks/{}/completion", task.id))
        .acting_as(&member)
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    Ok(())
}

#[laravel::test]
async fn automation_skips_moves_that_would_complete_a_blocked_task(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let blocker = task_in(&project, &columns[0]).await?;
    create!(AutomationRule::factory() {
        organization: &organization,
        project: &project,
        trigger: Trigger::TaskCreated,
        actions: Json(vec![RuleAction {
            kind: ActionType::MoveToColumn,
            value: json!(columns[2].id),
        }]),
    })
    .await?;
    let created = create!(Task::factory() { project: &project, column: &columns[0], position: 1 }).await?;
    create!(TaskDependency {
        task: &created,
        blocked_by_id: blocker.id
    })
    .await?;

    app.listener(automation::task_created, created_by(&created, member.id))
        .await?;

    let created = Task::find_or_fail(created.id).await?;

    assert!(created.is_open());
    assert_eq!(created.column_id, columns[0].id);

    app.listener(automation::task_created, created_by(&blocker, member.id))
        .await?;

    assert!(Task::find_or_fail(blocker.id).await?.completed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn permissions_are_checked_before_the_input(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;

    app.post(format!("/tasks/{}/dependencies", task.id))
        .acting_as(&guest)
        .inertia(json!({}))
        .await
        .assert_forbidden();
    app.post(format!("/tasks/{}/dependencies", task.id))
        .acting_as(&outsider().await?)
        .inertia(json!({}))
        .await
        .assert_not_found();

    Ok(())
}
