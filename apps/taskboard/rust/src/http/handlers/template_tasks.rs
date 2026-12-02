use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::tasks;
use crate::models::{Project, ProjectPolicy, TaskTemplate, User};

/// Creates a task from the template, as the task form would, with its labels and checklist.
pub async fn store(Authenticated(user): Authenticated<User>, task_template: TaskTemplate) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task_template.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    let task = actions::templates::create_task(&task_template, &project, &user).await?;
    let message = format!("Task {} created from {}.", task.key(&project), task_template.name);

    Ok(redirect!(tasks::show, &task).with("success", message))
}
