use laravel::prelude::*;
use taskboard_core::models::{Project, ProjectPolicy, Task, User, Watcher};

use crate::handlers::tasks;

pub async fn store(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::comment, &project).await?;

    Watcher::watch(task.id, user.id).await?;

    Ok(redirect!(tasks::show, &task).with("success", "You're watching this task."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::comment, &project).await?;

    task.watchers().filter(Watcher::user_id.eq(user.id)).delete().await?;

    Ok(redirect!(tasks::show, &task).with("success", "You've stopped watching this task."))
}
