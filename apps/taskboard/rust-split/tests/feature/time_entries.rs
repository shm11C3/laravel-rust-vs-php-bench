use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use taskboard_core::models::{Project, Role, Task, TimeEntry};

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_with_board, task_in};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let entry = TimeEntry::factory().create().await?;

    app.get(format!("/tasks/{}/time-entries", entry.task_id))
        .await
        .assert_redirect_to("/login");
    app.post(format!("/tasks/{}/time-entries", entry.task_id))
        .inertia(json!({ "spent_on": "2026-12-01", "minutes": 30, "note": null }))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/time-entries/{}", entry.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn viewers_see_entries_newest_first_with_a_total(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    create!(TimeEntry::factory() { task: &task, spent_on: date(2026, 11, 1), minutes: 30 }).await?;
    let latest =
        create!(TimeEntry::factory() { task: &task, user: &guest, spent_on: date(2026, 11, 20), minutes: 90 }).await?;

    app.get(format!("/tasks/{}/time-entries", task.id))
        .acting_as(&guest)
        .await
        .assert_ok()
        .assert_inertia()
        .component("TimeEntries/Index")
        .equals("task.id", task.id)
        .equals("task.key", task.key(&project))
        .has_count("entries", 2)
        .equals("entries.0.id", latest.id)
        .equals("entries.0.spent_on", "2026-11-20")
        .equals("entries.0.user", json!({ "id": guest.id, "name": guest.name }))
        .equals("entries.0.can_delete", true)
        .equals("entries.1.can_delete", false)
        .equals("total_minutes", 120);

    app.get(format!("/tasks/{}/time-entries", task.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn members_can_log_time(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;

    app.post(format!("/tasks/{}/time-entries", task.id))
        .acting_as(&member)
        .inertia(json!({ "spent_on": "2026-12-01", "minutes": 45, "note": "Pairing" }))
        .await
        .assert_redirect_to(format!("/tasks/{}/time-entries", task.id));

    app.assert_database_has(
        "time_entries",
        json!({ "task_id": task.id, "user_id": member.id, "minutes": 45, "note": "Pairing" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn time_entries_are_validated(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let from = format!("/tasks/{}/time-entries", task.id);

    app.post(format!("/tasks/{}/time-entries", task.id))
        .acting_as(&member)
        .from(&from)
        .inertia(json!({ "spent_on": "yesterday", "minutes": 1441, "note": "x".repeat(501) }))
        .await
        .assert_redirect_back_with_errors(&["spent_on", "minutes", "note"]);
    app.post(format!("/tasks/{}/time-entries", task.id))
        .acting_as(&member)
        .from(&from)
        .inertia(json!({ "spent_on": null, "minutes": 0 }))
        .await
        .assert_redirect_back_with_errors(&["spent_on", "minutes"]);

    Ok(())
}

#[laravel::test]
async fn guests_and_archived_projects_cannot_log_time(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let admin = member_of(&organization, Role::Admin).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let archived = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let frozen = Task::factory().recycle(&archived).create().await?;
    let body = json!({ "spent_on": "2026-12-01", "minutes": 30 });

    app.post(format!("/tasks/{}/time-entries", task.id))
        .acting_as(&guest)
        .inertia(body.clone())
        .await
        .assert_forbidden();
    app.post(format!("/tasks/{}/time-entries", frozen.id))
        .acting_as(&admin)
        .inertia(body)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn only_the_logger_or_an_admin_can_delete_entries(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let admin = member_of(&organization, Role::Admin).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let mine = create!(TimeEntry::factory() { task: &task, user: &member }).await?;
    let theirs = create!(TimeEntry::factory() { task: &task }).await?;

    app.delete(format!("/time-entries/{}", theirs.id))
        .acting_as(&member)
        .await
        .assert_forbidden();
    app.delete(format!("/time-entries/{}", theirs.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();
    app.delete(format!("/time-entries/{}", mine.id))
        .acting_as(&member)
        .await
        .assert_redirect_to(format!("/tasks/{}/time-entries", task.id));
    app.delete(format!("/time-entries/{}", theirs.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_model_missing(&mine).await;
    app.assert_model_missing(&theirs).await;

    Ok(())
}
