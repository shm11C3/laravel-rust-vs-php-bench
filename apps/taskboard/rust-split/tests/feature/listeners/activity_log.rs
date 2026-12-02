use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::events::{AttachmentUploaded, MemberJoined, TaskAssigned, TaskMoved, TaskUpdated};
use taskboard_core::models::{Activity, ActivityKind, Attachment, Membership, Role, Task};
use taskboard_core::support::changes::Changes;
use taskboard_listeners::listeners::activity_log;

use crate::support::{InertiaVisit, organization_with, project_with_board, task_in};

async fn only_activity() -> laravel::Result<Activity> {
    let mut activities = Activity::query().get().await?;

    assert_eq!(activities.len(), 1);

    Ok(activities.remove(0))
}

#[laravel::test]
async fn moves_are_logged_with_both_columns(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[1]).await?;

    app.listener(
        activity_log::task_moved,
        TaskMoved {
            task_id: task.id,
            project_id: project.id,
            user_id: member.id,
            from_column_id: columns[0].id,
            to_column_id: columns[1].id,
        },
    )
    .await?;

    let activity = only_activity().await?;

    assert_eq!(activity.organization_id, organization.id);
    assert_eq!(activity.project_id, Some(project.id));
    assert_eq!(activity.task_id, Some(task.id));
    assert_eq!(activity.user_id, member.id);
    assert_eq!(activity.kind, ActivityKind::TaskMoved);
    assert_eq!(
        activity.properties,
        json!({ "from_column": columns[0].id, "to_column": columns[1].id })
    );

    Ok(())
}

#[laravel::test]
async fn updates_and_assignments_keep_their_details(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let mut changes = Changes::default();

    changes.record("title", &"Old", &"New")?;

    app.listener(
        activity_log::task_updated,
        TaskUpdated {
            task_id: task.id,
            project_id: project.id,
            user_id: member.id,
            changes,
        },
    )
    .await?;
    app.listener(
        activity_log::task_assigned,
        TaskAssigned {
            task_id: task.id,
            project_id: project.id,
            user_id: member.id,
            from: Some(member.id),
            to: None,
        },
    )
    .await?;

    let activities = Activity::query().order_by(Activity::id).get().await?;

    assert_eq!(activities[0].kind, ActivityKind::TaskUpdated);
    assert_eq!(
        activities[0].properties,
        json!({ "changes": { "title": ["Old", "New"] } })
    );
    assert_eq!(activities[1].kind, ActivityKind::TaskAssigned);
    assert_eq!(activities[1].properties, json!({ "from": member.id, "to": null }));

    Ok(())
}

#[laravel::test]
async fn uploads_are_logged_with_the_filename(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let attachment = create!(Attachment::factory() { task: &task, filename: "plan.pdf" }).await?;

    app.listener(
        activity_log::attachment_uploaded,
        AttachmentUploaded {
            attachment_id: attachment.id,
            task_id: task.id,
            project_id: project.id,
            user_id: member.id,
        },
    )
    .await?;

    let activity = only_activity().await?;

    assert_eq!(activity.kind, ActivityKind::AttachmentUploaded);
    assert_eq!(
        activity.properties,
        json!({ "attachment_id": attachment.id, "filename": "plan.pdf" })
    );

    Ok(())
}

#[laravel::test]
async fn joining_is_logged_on_the_organization_alone(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let membership = Membership::query()
        .filter(Membership::user_id.eq(member.id))
        .first_or_fail()
        .await?;

    app.listener(
        activity_log::member_joined,
        MemberJoined {
            organization_id: organization.id,
            user_id: member.id,
            membership_id: membership.id,
        },
    )
    .await?;

    let activity = only_activity().await?;

    assert_eq!(activity.kind, ActivityKind::MemberJoined);
    assert_eq!(activity.organization_id, organization.id);
    assert_eq!(activity.project_id, None);
    assert_eq!(activity.task_id, None);
    assert_eq!(activity.properties, json!({}));

    Ok(())
}

#[laravel::test]
async fn creating_and_completing_a_task_fills_its_log(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, _) = project_with_board(&organization).await?;

    app.post(format!("/projects/{}/tasks", project.id))
        .acting_as(&member)
        .inertia(json!({ "title": "Write the report" }))
        .await
        .assert_redirect();

    let task = Task::query()
        .filter(Task::project_id.eq(project.id))
        .first_or_fail()
        .await?;

    app.post(format!("/tasks/{}/completion", task.id))
        .acting_as(&member)
        .inertia(json!({}))
        .await
        .assert_redirect();

    let kinds = Activity::query()
        .filter(Activity::task_id.eq(task.id))
        .order_by(Activity::id)
        .pluck(Activity::kind)
        .await?;

    assert_eq!(kinds, [ActivityKind::TaskCreated, ActivityKind::TaskCompleted]);

    Ok(())
}
