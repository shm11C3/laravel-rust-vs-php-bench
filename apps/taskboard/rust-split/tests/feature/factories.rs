use laravel::testing::prelude::*;
use taskboard_core::models::{
    Activity, ActivityKind, Attachment, AutomationRule, ChecklistItem, Comment, Mention, RuleCondition, SavedFilter,
    Task, TimeEntry, Trigger, UserNotification, Watcher, Webhook, WebhookDelivery, WebhookEvent,
};

#[laravel::test]
async fn task_records_round_trip_through_their_tables(_app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;
    let subtask = Task::factory().create().parent(&task).await?;

    ChecklistItem::factory()
        .for_(ChecklistItem::task, &task)
        .create()
        .await?;
    Attachment::factory().for_(Attachment::task, &task).create().await?;
    TimeEntry::factory().for_(TimeEntry::task, &task).create().await?;
    Watcher::factory().for_(Watcher::task, &task).create().await?;
    let comment = Comment::factory().for_(Comment::task, &task).create().await?;
    Mention::factory().for_(Mention::comment, &comment).create().await?;

    let task = Task::query()
        .with((Task::subtasks, Task::comments.with(Comment::mentions)))
        .with_count((
            Task::checklist_items,
            Task::attachments,
            Task::time_entries,
            Task::watchers,
        ))
        .find_or_fail(task.id)
        .await?;

    assert_eq!(task.subtasks[0].id, subtask.id);
    assert_eq!(task.comments[0].mentions.len(), 1);
    assert_eq!(task.checklist_items.count(), 1);
    assert_eq!(task.attachments.count(), 1);
    assert_eq!(task.time_entries.count(), 1);
    assert_eq!(task.watchers.count(), 1);

    Ok(())
}

#[laravel::test]
async fn json_columns_round_trip(_app: Application) -> laravel::Result<()> {
    let activity = Activity::factory()
        .create()
        .kind(ActivityKind::TaskMoved)
        .properties(json!({ "from_column": 1, "to_column": 2 }))
        .await?;
    let notification = UserNotification::factory().create().await?;
    let filter = SavedFilter::factory().create().await?;
    let rule = AutomationRule::factory().create().await?;
    let delivery = WebhookDelivery::factory().create().await?;

    assert_eq!(Activity::find_or_fail(activity.id).await?.properties["to_column"], 2);
    assert_eq!(
        UserNotification::find_or_fail(notification.id).await?.data,
        notification.data
    );
    assert_eq!(SavedFilter::find_or_fail(filter.id).await?.filters["status"], "open");

    let rule = AutomationRule::find_or_fail(rule.id).await?;
    assert_eq!(rule.trigger, Trigger::TaskCreated);
    assert_eq!(rule.conditions.as_slice(), [] as [RuleCondition; 0]);
    assert_eq!(rule.actions.len(), 1);

    let webhook = Webhook::find_or_fail(delivery.webhook_id).await?;

    assert_eq!(*webhook.events, [WebhookEvent::TaskCreated]);
    assert_eq!(
        serde_json::to_value(&webhook)?,
        json!({
            "id": webhook.id,
            "organization_id": webhook.organization_id,
            "url": webhook.url,
            "events": ["task.created"],
            "enabled": true,
            "last_delivered_at": null,
            "created_at": webhook.created_at,
            "updated_at": webhook.updated_at,
        })
    );

    Ok(())
}
