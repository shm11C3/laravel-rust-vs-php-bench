use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use taskboard_core::models::{Ability, Role, TimeEntry};

use crate::support::{BearerToken, member_named, organization_with, outsider, project_with_board, task_in, token_for};

#[laravel::test]
async fn time_entries_are_listed_latest_day_first_with_a_total(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let ada = member_named(&organization, "Ada", Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let older = create!(TimeEntry {
        task: &task,
        user: &ada,
        spent_on: date(2026, 12, 1),
        minutes: 30
    })
    .await?;
    let newer = create!(TimeEntry {
        task: &task,
        user: &ada,
        spent_on: date(2026, 12, 2),
        minutes: 45,
        note: "Review",
    })
    .await?;
    let token = token_for(&guest, &[Ability::Read]).await?;

    app.get(format!("/api/v1/tasks/{}/time-entries", task.id))
        .bearer(&token)
        .await
        .assert_ok()
        .assert_json_path("total_minutes", 75)
        .assert_json_count_at("data", 2)
        .assert_json_path("data.0.id", newer.id)
        .assert_json_path("data.0.spent_on", "2026-12-02")
        .assert_json_path("data.0.note", "Review")
        .assert_json_path("data.0.user", json!({ "id": ada.id, "name": "Ada" }))
        .assert_json_path("data.1.id", older.id)
        .assert_json_path("data.1.note", json!(null));

    Ok(())
}

#[laravel::test]
async fn time_can_be_logged_through_the_api(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let token = token_for(&member, &[Ability::Write]).await?;

    app.post(format!("/api/v1/tasks/{}/time-entries", task.id))
        .bearer(&token)
        .json(json!({ "spent_on": "2026-12-02", "minutes": 90, "note": null }))
        .await
        .assert_status(201)
        .assert_json_path("data.minutes", 90)
        .assert_json_path("data.spent_on", "2026-12-02")
        .assert_json_path("data.user.id", member.id);

    let entry = TimeEntry::first_where(TimeEntry::task_id.eq(task.id))
        .await?
        .or_abort(404)?;

    assert_eq!(entry.user_id, member.id);
    assert_eq!(entry.minutes, 90);

    Ok(())
}

#[laravel::test]
async fn logged_time_is_validated_after_permissions(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (guest_org, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let (guest_project, guest_columns) = project_with_board(&guest_org).await?;
    let guest_task = task_in(&guest_project, &guest_columns[0]).await?;
    let token = token_for(&member, &[Ability::Write]).await?;

    for (body, field) in [
        (json!({ "minutes": 30 }), "spent_on"),
        (json!({ "spent_on": "2026-12-02", "minutes": 0 }), "minutes"),
        (json!({ "spent_on": "2026-12-02", "minutes": 1441 }), "minutes"),
    ] {
        app.post(format!("/api/v1/tasks/{}/time-entries", task.id))
            .bearer(&token)
            .json(body)
            .await
            .assert_status(422)
            .assert_invalid(&[field]);
    }

    app.post(format!("/api/v1/tasks/{}/time-entries", guest_task.id))
        .bearer(&token_for(&guest, &[Ability::Write]).await?)
        .json(json!({}))
        .await
        .assert_status(403);
    app.get(format!("/api/v1/tasks/{}/time-entries", task.id))
        .bearer(&token_for(&outsider().await?, &[Ability::Read]).await?)
        .await
        .assert_status(404);

    assert_eq!(TimeEntry::query().count().await?, 0);

    Ok(())
}
