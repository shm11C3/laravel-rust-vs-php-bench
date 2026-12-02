use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::events::TaskUpdated;
use taskboard_core::models::{Milestone, Role, Task};

use crate::support::{InertiaVisit, organization_with, project_in, project_with_board};

fn changes(title: &str, milestone_id: Option<i64>) -> serde_json::Value {
    json!({
        "title": title,
        "description": null,
        "priority": "none",
        "due_on": null,
        "estimate_minutes": null,
        "recurrence": "none",
        "milestone_id": milestone_id,
    })
}

#[laravel::test]
async fn tasks_can_be_created_in_a_milestone(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, _) = project_with_board(&organization).await?;
    let milestone = create!(Milestone::factory().closed() { project: &project }).await?;

    app.post(format!("/projects/{}/tasks", project.id))
        .acting_as(&member)
        .inertia(json!({ "title": "Ship", "milestone_id": milestone.id }))
        .await
        .assert_redirect();

    let task = Task::first_where(Task::project_id.eq(project.id))
        .await?
        .or_abort(404)?;

    assert_eq!(task.milestone_id, Some(milestone.id));

    Ok(())
}

#[laravel::test]
async fn milestones_must_belong_to_the_tasks_project(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let elsewhere = create!(Milestone::factory() { project: &project_in(&organization).await? }).await?;
    let task = create!(Task::factory() { project: &project, column: &columns[0], position: 0 }).await?;
    let from = format!("/tasks/{}", task.id);

    app.post(format!("/projects/{}/tasks", project.id))
        .acting_as(&member)
        .from(&from)
        .inertia(json!({ "title": "Ship", "milestone_id": elsewhere.id }))
        .await
        .assert_redirect_back_with_errors(&["milestone_id"]);
    app.put(format!("/tasks/{}", task.id))
        .acting_as(&member)
        .from(&from)
        .inertia(changes("Ship", Some(elsewhere.id)))
        .await
        .assert_redirect_back_with_errors(&["milestone_id"]);

    assert_eq!(project.tasks().count().await?, 1);
    assert_eq!(Task::find_or_fail(task.id).await?.milestone_id, None);

    Ok(())
}

#[laravel::test]
async fn updating_moves_a_task_between_milestones_and_announces_it(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let milestone = create!(Milestone::factory() { project: &project }).await?;
    let task = create!(Task::factory() { project: &project, column: &columns[0], position: 0, title: "Ship" }).await?;
    let events = event::fake();

    app.put(format!("/tasks/{}", task.id))
        .acting_as(&member)
        .inertia(changes("Ship", Some(milestone.id)))
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    assert_eq!(Task::find_or_fail(task.id).await?.milestone_id, Some(milestone.id));
    events.assert_dispatched_where::<TaskUpdated>(|event| {
        serde_json::to_value(&event.changes).ok() == Some(json!({ "milestone_id": [null, milestone.id] }))
    });

    Ok(())
}

#[laravel::test]
async fn leaving_out_the_milestone_keeps_it_and_null_clears_it(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let milestone = create!(Milestone::factory() { project: &project }).await?;
    let task =
        create!(Task::factory() { project: &project, column: &columns[0], position: 0, milestone: &milestone }).await?;
    let mut body = changes("Renamed", None);

    body.as_object_mut().map(|fields| fields.remove("milestone_id"));

    app.put(format!("/tasks/{}", task.id))
        .acting_as(&member)
        .inertia(body)
        .await
        .assert_redirect();

    assert_eq!(Task::find_or_fail(task.id).await?.milestone_id, Some(milestone.id));

    app.put(format!("/tasks/{}", task.id))
        .acting_as(&member)
        .inertia(changes("Renamed", None))
        .await
        .assert_redirect();

    assert_eq!(Task::find_or_fail(task.id).await?.milestone_id, None);

    Ok(())
}

#[laravel::test]
async fn task_summaries_carry_the_milestone(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let milestone = create!(Milestone::factory() { project: &project }).await?;
    create!(Task::factory() { project: &project, column: &columns[0], position: 0, milestone: &milestone }).await?;

    app.get(format!("/projects/{}/tasks", project.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .equals("tasks.data.0.milestone_id", milestone.id);

    Ok(())
}
