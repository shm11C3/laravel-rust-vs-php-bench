use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::tasks;
use crate::models::{Project, ProjectPolicy, Task, User};

pub async fn store(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    let task = actions::tasks::complete(task, &user).await?;

    Ok(redirect!(tasks::show, &task).with("success", "Task completed."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    let task = actions::tasks::reopen(task, &user).await?;

    Ok(redirect!(tasks::show, &task).with("success", "Task reopened."))
}
