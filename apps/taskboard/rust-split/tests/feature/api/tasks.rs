use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use taskboard_core::events::TaskUpdated;
use taskboard_core::models::{Ability, Milestone, Priority, Project, Recurrence, Role, Task};

use crate::support::{BearerToken, organization_with, outsider, project_in, project_with_board, token_for};

#[laravel::test]
async fn a_task_reads_like_the_task_page(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = create!(Task::factory() {
        project: &project,
        column: &columns[1],
        number: 9,
        title: "Read me",
        description: "All of it",
        estimate_minutes: 30,
        position: 0,
    })
    .await?;
    let token = token_for(&guest, &[Ability::Read]).await?;

    app.get(format!("/api/v1/tasks/{}", task.id))
        .bearer(&token)
        .await
        .assert_ok()
        .assert_json_path("data.id", task.id)
        .assert_json_path("data.key", format!("{}-9", project.key))
        .assert_json_path("data.description", "All of it")
        .assert_json_path("data.estimate_minutes", 30)
        .assert_json_path("data.column", json!({ "id": columns[1].id, "name": "In Progress" }))
        .assert_json_path("data.milestone_id", json!(null))
        .assert_json_structure(json!({ "data": ["reporter", "parent", "recurrence", "labels"] }));

    Ok(())
}

#[laravel::test]
async fn hidden_tasks_are_not_found(app: Application) -> laravel::Result<()> {
    let stranger = outsider().await?;
    let task = Task::factory().create().await?;
    let token = token_for(&stranger, &[Ability::Read, Ability::Write]).await?;

    app.get(format!("/api/v1/tasks/{}", task.id))
        .bearer(&token)
        .await
        .assert_status(404);
    app.patch(format!("/api/v1/tasks/{}", task.id))
        .bearer(&token)
        .json(json!({ "title": "" }))
        .await
        .assert_status(404);
    app.delete(format!("/api/v1/tasks/{}", task.id))
        .bearer(&token)
        .await
        .assert_status(404);

    assert!(Task::find(task.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn patching_changes_only_the_fields_sent(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let milestone = create!(Milestone::factory() { project: &project }).await?;
    let task = create!(Task::factory() {
        project: &project,
        column: &columns[0],
        position: 0,
        title: "Before",
        description: "Keep me",
        priority: Priority::High,
        recurrence: Recurrence::Weekly,
        due_on: date(2026, 12, 24),
    })
    .await?;
    let token = token_for(&member, &[Ability::Write]).await?;
    let events = event::fake();

    app.patch(format!("/api/v1/tasks/{}", task.id))
        .bearer(&token)
        .json(json!({ "title": "After", "priority": null, "milestone_id": milestone.id }))
        .await
        .assert_ok()
        .assert_json_path("data.title", "After")
        .assert_json_path("data.priority", "none")
        .assert_json_path("data.milestone_id", milestone.id)
        .assert_json_path("data.description", "Keep me");

    let task = Task::find_or_fail(task.id).await?;

    assert_eq!(task.title, "After");
    assert_eq!(task.priority, Priority::None);
    assert_eq!(task.recurrence, Recurrence::Weekly);
    assert_eq!(task.due_on, Some(date(2026, 12, 24)));
    assert_eq!(task.description.as_deref(), Some("Keep me"));
    events.assert_dispatched_where::<TaskUpdated>(|event| {
        serde_json::to_value(&event.changes).ok()
            == Some(json!({
                "title": ["Before", "After"],
                "priority": ["high", "none"],
                "milestone_id": [null, milestone.id],
            }))
    });

    Ok(())
}

#[laravel::test]
async fn patched_fields_are_validated(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let elsewhere = create!(Milestone::factory() { project: &project_in(&organization).await? }).await?;
    let task = create!(Task::factory() { project: &project, column: &columns[0], position: 0, title: "Same" }).await?;
    let token = token_for(&member, &[Ability::Write]).await?;

    let invalid = [
        (json!({ "title": "" }), "title"),
        (json!({ "title": "x".repeat(201) }), "title"),
        (json!({ "priority": "critical" }), "priority"),
        (json!({ "estimate_minutes": 0 }), "estimate_minutes"),
        (json!({ "due_on": "soon" }), "due_on"),
        (json!({ "milestone_id": elsewhere.id }), "milestone_id"),
    ];

    for (body, field) in invalid {
        app.patch(format!("/api/v1/tasks/{}", task.id))
            .bearer(&token)
            .json(body)
            .await
            .assert_status(422)
            .assert_invalid(&[field]);
    }

    assert_eq!(Task::find_or_fail(task.id).await?.title, "Same");

    Ok(())
}

#[laravel::test]
async fn permissions_are_checked_before_the_input(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = create!(Task::factory() { project: &project, column: &columns[0], position: 0 }).await?;
    let token = token_for(&guest, &[Ability::Write]).await?;

    app.patch(format!("/api/v1/tasks/{}", task.id))
        .bearer(&token)
        .json(json!({ "title": "" }))
        .await
        .assert_status(403);
    app.delete(format!("/api/v1/tasks/{}", task.id))
        .bearer(&token)
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn archived_projects_refuse_api_writes(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let project = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let task = create!(Task::factory() { project: &project, position: 0 }).await?;
    let token = token_for(&admin, &[Ability::Read, Ability::Write]).await?;

    app.get(format!("/api/v1/tasks/{}", task.id))
        .bearer(&token)
        .await
        .assert_ok();
    app.patch(format!("/api/v1/tasks/{}", task.id))
        .bearer(&token)
        .json(json!({ "title": "Nope" }))
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn tasks_can_be_deleted_through_the_api(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = create!(Task::factory() { project: &project, column: &columns[0], position: 0 }).await?;
    let token = token_for(&member, &[Ability::Write]).await?;

    app.delete(format!("/api/v1/tasks/{}", task.id))
        .bearer(&token)
        .await
        .assert_no_content();

    assert!(Task::find(task.id).await?.is_none());

    Ok(())
}
