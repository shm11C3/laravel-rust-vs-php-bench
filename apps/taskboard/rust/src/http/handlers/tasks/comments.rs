use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::tasks;
use crate::models::{Comment, Project, ProjectPolicy, Task, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CommentForm {
    #[validate(required, max_length(10000))]
    body: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    task: Task,
    Valid(input): Valid<CommentForm>,
) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::comment, &project).await?;

    actions::comments::post(&task, &project, &user, input.body).await?;

    Ok(redirect!(tasks::show, &task).with("success", "Comment posted."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    comment: Comment,
    Valid(input): Valid<CommentForm>,
) -> laravel::Result<Redirect> {
    let task = Task::find_or_fail(comment.task_id).await?;
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::change_contribution, (&project, &comment.user_id))
        .await?;

    actions::comments::edit(comment, &project, &user, input.body).await?;

    Ok(redirect!(tasks::show, &task).with("success", "Comment updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, comment: Comment) -> laravel::Result<Redirect> {
    let task = Task::find_or_fail(comment.task_id).await?;
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::change_contribution, (&project, &comment.user_id))
        .await?;

    comment.delete().await?;

    Ok(redirect!(tasks::show, &task).with("success", "Comment deleted."))
}
