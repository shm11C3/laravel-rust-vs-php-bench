use laravel::prelude::*;
use taskboard_core::models::{Project, ProjectPolicy, Task, User};
use taskboard_domain::actions;

use crate::handlers::tasks;

#[laravel::input]
#[validate(authenticated)]
pub struct Assignment {
    assignee_id: Option<i64>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    task: Task,
    Valid(input): Valid<Assignment>,
) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    actions::tasks::ensure_assignable(&project, input.assignee_id).await?;

    let task = actions::tasks::assign(task, input.assignee_id, &user).await?;

    Ok(redirect!(tasks::show, &task).with("success", "Assignee updated."))
}
