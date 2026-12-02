use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::events::{CommentEdited, CommentPosted, TaskAssigned};
use taskboard_core::models::{Comment, NotificationKind, Role, UserNotification, Watcher};
use taskboard_listeners::listeners::notifications;
use taskboard_listeners::mail::{MentionedMail, TaskAssignedMail};

use crate::support::{member_named, organization_with, project_with_board, task_in};

async fn notifications_of(user_id: i64) -> laravel::Result<Vec<UserNotification>> {
    UserNotification::query()
        .filter(UserNotification::user_id.eq(user_id))
        .order_by(UserNotification::id)
        .get()
        .await
}

#[laravel::test]
async fn assignees_are_notified_and_emailed(app: Application) -> laravel::Result<()> {
    let (organization, _) = organization_with(Role::Owner).await?;
    let actor = member_named(&organization, "Grace", Role::Member).await?;
    let assignee = member_named(&organization, "Ada", Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let mail = mail::fake();

    app.listener(
        notifications::notify_assignee,
        TaskAssigned {
            task_id: task.id,
            project_id: project.id,
            user_id: actor.id,
            from: None,
            to: Some(assignee.id),
        },
    )
    .await?;

    let notifications = notifications_of(assignee.id).await?;

    assert_eq!(notifications.len(), 1);
    assert_eq!(notifications[0].kind, NotificationKind::TaskAssigned);
    assert_eq!(notifications[0].task_id, Some(task.id));
    assert_eq!(
        serde_json::to_value(&notifications[0].data)?,
        json!({ "task_key": task.key(&project), "task_title": task.title, "actor_name": "Grace" })
    );
    mail.assert_queued_where::<TaskAssignedMail>(|queued| {
        queued.has_to(&assignee.email) && queued.subject() == format!("Grace assigned you to {}", task.key(&project))
    });

    Ok(())
}

#[laravel::test]
async fn nobody_hears_about_assigning_themselves_or_unassigning(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let mail = mail::fake();

    for to in [Some(member.id), None] {
        app.listener(
            notifications::notify_assignee,
            TaskAssigned {
                task_id: task.id,
                project_id: project.id,
                user_id: member.id,
                from: None,
                to,
            },
        )
        .await?;
    }

    assert_eq!(UserNotification::query().count().await?, 0);
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn comments_notify_mentioned_members_and_other_watchers(app: Application) -> laravel::Result<()> {
    let (organization, _) = organization_with(Role::Owner).await?;
    let author = member_named(&organization, "Linus", Role::Member).await?;
    let mentioned = member_named(&organization, "Ada", Role::Member).await?;
    let watcher = member_named(&organization, "Grace", Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let body = format!("@ada {}", "x".repeat(120));
    let comment = create!(Comment::factory() { task: &task, author: &author, body: &body }).await?;

    for user in [&author, &mentioned, &watcher] {
        Watcher::watch(task.id, user.id).await?;
    }

    let mail = mail::fake();

    app.listener(
        notifications::notify_discussion,
        CommentPosted {
            comment_id: comment.id,
            task_id: task.id,
            project_id: project.id,
            user_id: author.id,
            mentioned_user_ids: vec![mentioned.id],
        },
    )
    .await?;

    let excerpt = format!("{}...", body.chars().take(100).collect::<String>());
    let mentions = notifications_of(mentioned.id).await?;
    let comments = notifications_of(watcher.id).await?;

    assert_eq!(mentions.len(), 1);
    assert_eq!(mentions[0].kind, NotificationKind::Mentioned);
    assert_eq!(mentions[0].data.excerpt.as_deref(), Some(excerpt.as_str()));
    assert_eq!(mentions[0].data.actor_name.as_deref(), Some("Linus"));
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0].kind, NotificationKind::Commented);
    assert!(notifications_of(author.id).await?.is_empty());
    mail.assert_queued_times::<MentionedMail>(1);
    mail.assert_queued_where::<MentionedMail>(|queued| {
        queued.has_to(&mentioned.email) && queued.mailable().excerpt == excerpt
    });

    Ok(())
}

#[laravel::test]
async fn edits_notify_only_newly_mentioned_members(app: Application) -> laravel::Result<()> {
    let (organization, author) = organization_with(Role::Member).await?;
    let newcomer = member_named(&organization, "Ada", Role::Member).await?;
    let watcher = member_named(&organization, "Grace", Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let comment = create!(Comment::factory() { task: &task, author: &author, body: "Now @ada" }).await?;

    Watcher::watch(task.id, watcher.id).await?;

    let mail = mail::fake();

    app.listener(
        notifications::notify_new_mentions,
        CommentEdited {
            comment_id: comment.id,
            task_id: task.id,
            project_id: project.id,
            user_id: author.id,
            mentioned_user_ids: vec![newcomer.id],
        },
    )
    .await?;

    assert_eq!(
        notifications_of(newcomer.id).await?[0].kind,
        NotificationKind::Mentioned
    );
    assert!(notifications_of(watcher.id).await?.is_empty());
    mail.assert_queued_where::<MentionedMail>(|queued| queued.has_to(&newcomer.email));

    Ok(())
}
