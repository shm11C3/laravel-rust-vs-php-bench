use app::events::TaskUpdated;
use app::models::{Label, Role, Task, TaskLabel};
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{InertiaVisit, organization_with, outsider, project_with_board, task_in};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.put(format!("/tasks/{}/labels", task.id))
        .inertia(json!({ "label_ids": [] }))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn members_can_replace_a_tasks_labels(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let bug = create!(Label::factory() { project: &project }).await?;
    let feature = create!(Label::factory() { project: &project }).await?;
    TaskLabel::attach(task.id, &[bug.id]).await?;
    let events = event::fake();

    app.put(format!("/tasks/{}/labels", task.id))
        .acting_as(&member)
        .inertia(json!({ "label_ids": [feature.id] }))
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    assert_eq!(TaskLabel::label_ids(task.id).await?, [feature.id]);
    events.assert_dispatched_where::<TaskUpdated>(|event| {
        serde_json::to_value(&event.changes).ok() == Some(json!({ "labels": [[bug.id], [feature.id]] }))
    });

    app.put(format!("/tasks/{}/labels", task.id))
        .acting_as(&member)
        .inertia(json!({ "label_ids": [] }))
        .await
        .assert_redirect();

    assert_eq!(TaskLabel::label_ids(task.id).await?, Vec::<i64>::new());
    events.assert_dispatched_times::<TaskUpdated>(2);

    Ok(())
}

#[laravel::test]
async fn an_unchanged_set_of_labels_announces_nothing(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let bug = create!(Label::factory() { project: &project }).await?;
    TaskLabel::attach(task.id, &[bug.id]).await?;
    let events = event::fake();

    app.put(format!("/tasks/{}/labels", task.id))
        .acting_as(&member)
        .inertia(json!({ "label_ids": [bug.id, bug.id] }))
        .await
        .assert_redirect();

    events.assert_not_dispatched::<TaskUpdated>();

    Ok(())
}

#[laravel::test]
async fn labels_must_come_from_the_tasks_project(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let foreign = Label::factory().create().await?;

    app.put(format!("/tasks/{}/labels", task.id))
        .acting_as(&member)
        .from(&format!("/tasks/{}", task.id))
        .inertia(json!({ "label_ids": [foreign.id] }))
        .await
        .assert_redirect_back_with_errors(&["label_ids"]);

    assert_eq!(TaskLabel::label_ids(task.id).await?, Vec::<i64>::new());

    Ok(())
}

#[laravel::test]
async fn guests_and_outsiders_cannot_change_labels(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;

    app.put(format!("/tasks/{}/labels", task.id))
        .acting_as(&guest)
        .inertia(json!({ "label_ids": [] }))
        .await
        .assert_forbidden();
    app.put(format!("/tasks/{}/labels", task.id))
        .acting_as(&outsider().await?)
        .inertia(json!({ "label_ids": [] }))
        .await
        .assert_not_found();

    Ok(())
}
