use laravel::event::{Event, listener};
use laravel::model::create;
use serde_json::{Value, json};
use taskboard_core::events::{
    AttachmentUploaded, CommentPosted, MemberJoined, TaskAssigned, TaskCompleted, TaskCreated, TaskMoved, TaskReopened,
    TaskUpdated,
};
use taskboard_core::models::{Activity, ActivityKind, Attachment, Project};

#[listener]
pub async fn task_created(event: Event<TaskCreated>) -> laravel::Result<()> {
    record(
        event.project_id,
        event.task_id,
        event.user_id,
        ActivityKind::TaskCreated,
        json!({}),
    )
    .await
}

#[listener]
pub async fn task_updated(event: Event<TaskUpdated>) -> laravel::Result<()> {
    let properties = json!({ "changes": event.changes });

    record(
        event.project_id,
        event.task_id,
        event.user_id,
        ActivityKind::TaskUpdated,
        properties,
    )
    .await
}

#[listener]
pub async fn task_moved(event: Event<TaskMoved>) -> laravel::Result<()> {
    let properties = json!({ "from_column": event.from_column_id, "to_column": event.to_column_id });

    record(
        event.project_id,
        event.task_id,
        event.user_id,
        ActivityKind::TaskMoved,
        properties,
    )
    .await
}

#[listener]
pub async fn task_assigned(event: Event<TaskAssigned>) -> laravel::Result<()> {
    let properties = json!({ "from": event.from, "to": event.to });

    record(
        event.project_id,
        event.task_id,
        event.user_id,
        ActivityKind::TaskAssigned,
        properties,
    )
    .await
}

#[listener]
pub async fn task_completed(event: Event<TaskCompleted>) -> laravel::Result<()> {
    record(
        event.project_id,
        event.task_id,
        event.user_id,
        ActivityKind::TaskCompleted,
        json!({}),
    )
    .await
}

#[listener]
pub async fn task_reopened(event: Event<TaskReopened>) -> laravel::Result<()> {
    record(
        event.project_id,
        event.task_id,
        event.user_id,
        ActivityKind::TaskReopened,
        json!({}),
    )
    .await
}

#[listener]
pub async fn comment_posted(event: Event<CommentPosted>) -> laravel::Result<()> {
    let properties = json!({ "comment_id": event.comment_id });

    record(
        event.project_id,
        event.task_id,
        event.user_id,
        ActivityKind::CommentPosted,
        properties,
    )
    .await
}

#[listener]
pub async fn attachment_uploaded(event: Event<AttachmentUploaded>) -> laravel::Result<()> {
    let attachment = Attachment::find_or_fail(event.attachment_id).await?;
    let properties = json!({ "attachment_id": attachment.id, "filename": attachment.filename });

    record(
        event.project_id,
        event.task_id,
        event.user_id,
        ActivityKind::AttachmentUploaded,
        properties,
    )
    .await
}

/// Joining happens to the organization, so the entry belongs to no project or task.
#[listener]
pub async fn member_joined(event: Event<MemberJoined>) -> laravel::Result<()> {
    create!(Activity {
        organization_id: event.organization_id,
        user_id: event.user_id,
        kind: ActivityKind::MemberJoined,
        properties: json!({}),
    })
    .await?;

    Ok(())
}

async fn record(
    project_id: i64,
    task_id: i64,
    user_id: i64,
    kind: ActivityKind,
    properties: Value,
) -> laravel::Result<()> {
    let project = Project::find_or_fail(project_id).await?;

    Activity::record(&project, task_id, user_id, kind, properties).await?;

    Ok(())
}
