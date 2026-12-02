use laravel::event::{Event, listener};
use laravel::mail;
use taskboard_core::events::{CommentEdited, CommentPosted, TaskAssigned};
use taskboard_core::models::{Comment, NotificationKind, Project, Task, User, UserNotification, Watcher};

use crate::mail::{MentionedMail, TaskAssignedMail};

/// The comment a notification is about, with what the messages show.
struct Discussion {
    comment: Comment,
    task: Task,
    project: Project,
    author: User,
}

impl Discussion {
    async fn load(comment_id: i64) -> laravel::Result<Self> {
        let comment = Comment::find_or_fail(comment_id).await?;
        let task = Task::find_or_fail(comment.task_id).await?;
        let project = Project::find_or_fail(task.project_id).await?;
        let author = User::find_or_fail(comment.user_id).await?;

        Ok(Self {
            comment,
            task,
            project,
            author,
        })
    }

    async fn notify(&self, user_id: i64, kind: NotificationKind) -> laravel::Result<()> {
        UserNotification::send(
            user_id,
            kind,
            &self.task,
            &self.project,
            Some(&self.author),
            Some(self.comment.excerpt()),
        )
        .await?;

        Ok(())
    }

    /// Mentioned members get a notification and an email.
    async fn notify_mentioned(&self, user_ids: &[i64]) -> laravel::Result<()> {
        if user_ids.is_empty() {
            return Ok(());
        }

        for user in User::find_many(user_ids.to_vec()).await? {
            self.notify(user.id, NotificationKind::Mentioned).await?;

            mail::to(&user)
                .queue(MentionedMail::new(
                    &self.comment,
                    &self.task,
                    &self.project,
                    &self.author,
                )?)
                .await?;
        }

        Ok(())
    }
}

/// Nobody is told about assigning a task to themselves.
#[listener]
pub async fn notify_assignee(event: Event<TaskAssigned>) -> laravel::Result<()> {
    let Some(assignee_id) = event.to.filter(|&id| id != event.user_id) else {
        return Ok(());
    };

    let task = Task::find_or_fail(event.task_id).await?;
    let project = Project::find_or_fail(event.project_id).await?;
    let actor = User::find_or_fail(event.user_id).await?;
    let assignee = User::find_or_fail(assignee_id).await?;

    UserNotification::send(
        assignee.id,
        NotificationKind::TaskAssigned,
        &task,
        &project,
        Some(&actor),
        None,
    )
    .await?;

    mail::to(&assignee)
        .queue(TaskAssignedMail::new(&task, &project, &actor)?)
        .await?;

    Ok(())
}

/// Mentioned members hear about a new comment by email too; the task's other watchers, apart
/// from the author, get a notification.
#[listener]
pub async fn notify_discussion(event: Event<CommentPosted>) -> laravel::Result<()> {
    let discussion = Discussion::load(event.comment_id).await?;

    discussion.notify_mentioned(&event.mentioned_user_ids).await?;

    let watcher_ids = Watcher::query()
        .filter(Watcher::task_id.eq(discussion.task.id))
        .filter(Watcher::user_id.ne(discussion.author.id))
        .filter(Watcher::user_id.is_not_in(&event.mentioned_user_ids))
        .order_by(Watcher::user_id)
        .pluck(Watcher::user_id)
        .await?;

    for user_id in watcher_ids {
        discussion.notify(user_id, NotificationKind::Commented).await?;
    }

    Ok(())
}

#[listener]
pub async fn notify_new_mentions(event: Event<CommentEdited>) -> laravel::Result<()> {
    if event.mentioned_user_ids.is_empty() {
        return Ok(());
    }

    Discussion::load(event.comment_id)
        .await?
        .notify_mentioned(&event.mentioned_user_ids)
        .await
}
