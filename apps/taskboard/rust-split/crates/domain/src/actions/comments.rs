use laravel::db;
use laravel::model::{create, update};
use taskboard_core::events::{CommentEdited, CommentPosted};
use taskboard_core::models::{Comment, Mention, Project, Task, User, UserRef, Watcher};
use taskboard_core::support::mentions;

/// Posts a comment, records whom it mentions, and makes its author a watcher of the task.
pub async fn post(task: &Task, project: &Project, author: &User, body: String) -> laravel::Result<Comment> {
    let mentioned = mentioned_in(project, author.id, &body).await?;

    db::transaction(async move |_| {
        let comment = create!(Comment { task, author, body }).await?;

        for &user_id in &mentioned {
            create!(Mention {
                comment: &comment,
                user_id,
            })
            .await?;
        }

        Watcher::watch(task.id, author.id).await?;

        CommentPosted {
            comment_id: comment.id,
            task_id: task.id,
            project_id: project.id,
            user_id: author.id,
            mentioned_user_ids: mentioned,
        }
        .dispatch()
        .await?;

        Ok(comment)
    })
    .await
}

/// Rewrites a comment's body and brings its mentions in line with it. Only the members the edit
/// newly mentions are announced.
pub async fn edit(mut comment: Comment, project: &Project, editor: &User, body: String) -> laravel::Result<Comment> {
    let mentioned = mentioned_in(project, comment.user_id, &body).await?;
    let existing = comment.mentions().pluck(Mention::user_id).await?;
    let added: Vec<i64> = mentioned
        .iter()
        .copied()
        .filter(|user_id| !existing.contains(user_id))
        .collect();

    db::transaction(async move |_| {
        update!(comment {
            body,
            edited_at: laravel::now(),
        })
        .await?;

        comment
            .mentions()
            .filter(Mention::user_id.is_not_in(&mentioned))
            .delete()
            .await?;

        for &user_id in &added {
            create!(Mention {
                comment: &comment,
                user_id,
            })
            .await?;
        }

        CommentEdited {
            comment_id: comment.id,
            task_id: comment.task_id,
            project_id: project.id,
            user_id: editor.id,
            mentioned_user_ids: added,
        }
        .dispatch()
        .await?;

        Ok(comment)
    })
    .await
}

async fn mentioned_in(project: &Project, author_id: i64, body: &str) -> laravel::Result<Vec<i64>> {
    if mentions::handles(body).next().is_none() {
        return Ok(Vec::new());
    }

    let members = UserRef::members_of(project.organization_id).await?;

    Ok(mentions::mentioned(body, &members, author_id))
}
