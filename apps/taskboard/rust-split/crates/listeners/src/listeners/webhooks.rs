use laravel::event::{Event, listener};
use serde_json::{Value, json};
use taskboard_core::events::{
    AttachmentUploaded, CommentPosted, MemberJoined, TaskAssigned, TaskCompleted, TaskCreated, TaskMoved, TaskUpdated,
};
use taskboard_core::models::{Attachment, Comment, Membership, Project, Task, User, Webhook, WebhookEvent};
use taskboard_domain::jobs::DeliverWebhook;

#[listener]
pub async fn task_created(event: Event<TaskCreated>) -> laravel::Result<()> {
    deliver_task(WebhookEvent::TaskCreated, event.task_id, event.project_id).await
}

#[listener]
pub async fn task_updated(event: Event<TaskUpdated>) -> laravel::Result<()> {
    deliver_task(WebhookEvent::TaskUpdated, event.task_id, event.project_id).await
}

#[listener]
pub async fn task_moved(event: Event<TaskMoved>) -> laravel::Result<()> {
    deliver_task(WebhookEvent::TaskMoved, event.task_id, event.project_id).await
}

#[listener]
pub async fn task_assigned(event: Event<TaskAssigned>) -> laravel::Result<()> {
    deliver_task(WebhookEvent::TaskAssigned, event.task_id, event.project_id).await
}

#[listener]
pub async fn task_completed(event: Event<TaskCompleted>) -> laravel::Result<()> {
    deliver_task(WebhookEvent::TaskCompleted, event.task_id, event.project_id).await
}

#[listener]
pub async fn comment_posted(event: Event<CommentPosted>) -> laravel::Result<()> {
    let project = Project::find_or_fail(event.project_id).await?;
    let webhooks = subscribers(project.organization_id, WebhookEvent::CommentPosted).await?;

    if webhooks.is_empty() {
        return Ok(());
    }

    let comment = Comment::find_or_fail(event.comment_id).await?;

    queue_deliveries(webhooks, WebhookEvent::CommentPosted, serde_json::to_value(&comment)?).await
}

#[listener]
pub async fn attachment_uploaded(event: Event<AttachmentUploaded>) -> laravel::Result<()> {
    let project = Project::find_or_fail(event.project_id).await?;
    let webhooks = subscribers(project.organization_id, WebhookEvent::AttachmentUploaded).await?;

    if webhooks.is_empty() {
        return Ok(());
    }

    let attachment = Attachment::find_or_fail(event.attachment_id).await?;

    queue_deliveries(
        webhooks,
        WebhookEvent::AttachmentUploaded,
        serde_json::to_value(&attachment)?,
    )
    .await
}

#[listener]
pub async fn member_joined(event: Event<MemberJoined>) -> laravel::Result<()> {
    let webhooks = subscribers(event.organization_id, WebhookEvent::MemberJoined).await?;

    if webhooks.is_empty() {
        return Ok(());
    }

    let membership = Membership::find_or_fail(event.membership_id).await?;
    let user = User::find_or_fail(membership.user_id).await?;
    let mut data = serde_json::to_value(&membership)?;

    data["user"] = json!({ "id": user.id, "name": user.name, "email": user.email });

    queue_deliveries(webhooks, WebhookEvent::MemberJoined, data).await
}

/// Task payloads carry the task's columns and its display key.
async fn deliver_task(event: WebhookEvent, task_id: i64, project_id: i64) -> laravel::Result<()> {
    let project = Project::find_or_fail(project_id).await?;
    let webhooks = subscribers(project.organization_id, event).await?;

    if webhooks.is_empty() {
        return Ok(());
    }

    let task = Task::find_or_fail(task_id).await?;
    let mut data = serde_json::to_value(&task)?;

    data["key"] = json!(task.key(&project));

    queue_deliveries(webhooks, event, data).await
}

async fn subscribers(organization_id: i64, event: WebhookEvent) -> laravel::Result<Vec<Webhook>> {
    Webhook::subscribed_to(organization_id, event).get().await
}

async fn queue_deliveries(webhooks: Vec<Webhook>, event: WebhookEvent, data: Value) -> laravel::Result<()> {
    let payload = json!({
        "event": event,
        "occurred_at": laravel::now().timestamp(),
        "data": data,
    });

    for webhook in webhooks {
        DeliverWebhook {
            webhook,
            event,
            payload: payload.clone(),
        }
        .dispatch()
        .await?;
    }

    Ok(())
}
