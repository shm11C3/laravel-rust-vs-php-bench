use laravel::prelude::*;
use laravel::validation::invalid;
use taskboard_core::models::{Project, ProjectPolicy, Task, User};
use taskboard_domain::actions;

use crate::handlers::tasks;

/// Why a task with open blockers can't be completed, wherever completing it is refused.
pub const BLOCKED: &str = "This task is blocked by unfinished tasks.";

pub async fn store(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    if task.is_open() && task.is_blocked().await? {
        invalid!(task => BLOCKED);
    }

    let task = actions::tasks::complete(task, &user).await?;

    Ok(redirect!(tasks::show, &task).with("success", "Task completed."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    let task = actions::tasks::reopen(task, &user).await?;

    Ok(redirect!(tasks::show, &task).with("success", "Task reopened."))
}
