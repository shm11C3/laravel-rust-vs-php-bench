use laravel::db::Json;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;
use taskboard_core::events::{CommentPosted, MemberJoined, TaskCreated};
use taskboard_core::models::{Comment, Membership, Role, Webhook, WebhookEvent};
use taskboard_domain::jobs::DeliverWebhook;
use taskboard_listeners::listeners::webhooks;

use crate::support::{organization_with, project_with_board, task_in};

#[laravel::test]
async fn subscribed_webhooks_get_a_delivery_queued(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (other_organization, _) = organization_with(Role::Owner).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let subscribed = create!(Webhook::factory() {
        organization: &organization,
        events: Json(vec![WebhookEvent::TaskMoved, WebhookEvent::TaskCreated]),
    })
    .await?;
    create!(Webhook::factory() { organization: &organization, events: Json(vec![WebhookEvent::TaskMoved]) }).await?;
    create!(Webhook::factory() { organization: &organization, enabled: false }).await?;
    create!(Webhook::factory() { organization: &other_organization }).await?;
    let queue = queue::fake();

    app.listener(
        webhooks::task_created,
        TaskCreated {
            task_id: task.id,
            project_id: project.id,
            user_id: member.id,
        },
    )
    .await?;

    queue.assert_pushed_times::<DeliverWebhook>(1);
    queue.assert_pushed_where::<DeliverWebhook>(|job| {
        job.webhook.id == subscribed.id
            && job.event == WebhookEvent::TaskCreated
            && job.payload["event"] == "task.created"
            && job.payload["occurred_at"].is_string()
            && job.payload["data"]["id"] == task.id
            && job.payload["data"]["key"] == task.key(&project)
            && job.payload["data"]["title"] == task.title.as_str()
    });

    Ok(())
}

#[laravel::test]
async fn comment_payloads_carry_the_comment(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let comment = create!(Comment::factory() { task: &task, author: &member, body: "Looks good" }).await?;
    create!(Webhook::factory() { organization: &organization, events: Json(vec![WebhookEvent::CommentPosted]) })
        .await?;
    let queue = queue::fake();

    app.listener(
        webhooks::comment_posted,
        CommentPosted {
            comment_id: comment.id,
            task_id: task.id,
            project_id: project.id,
            user_id: member.id,
            mentioned_user_ids: vec![],
        },
    )
    .await?;

    queue.assert_pushed_where::<DeliverWebhook>(|job| {
        job.payload["event"] == "comment.posted" && job.payload["data"]["body"] == "Looks good"
    });

    Ok(())
}

#[laravel::test]
async fn member_payloads_carry_the_new_member(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let membership = Membership::query()
        .filter(Membership::user_id.eq(member.id))
        .first_or_fail()
        .await?;
    create!(Webhook::factory() { organization: &organization, events: Json(vec![WebhookEvent::MemberJoined]) }).await?;
    let queue = queue::fake();

    app.listener(
        webhooks::member_joined,
        MemberJoined {
            organization_id: organization.id,
            user_id: member.id,
            membership_id: membership.id,
        },
    )
    .await?;

    queue.assert_pushed_where::<DeliverWebhook>(|job| {
        job.payload["data"]["role"] == "member"
            && job.payload["data"]["user"] == json!({ "id": member.id, "name": member.name, "email": member.email })
    });

    Ok(())
}
