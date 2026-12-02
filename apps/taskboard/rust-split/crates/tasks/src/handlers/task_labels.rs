use laravel::prelude::*;
use taskboard_core::models::{Project, ProjectPolicy, Task, User};
use taskboard_domain::actions;

use crate::handlers::tasks;

#[laravel::input]
#[validate(authenticated)]
pub struct TaskLabels {
    #[serde(default)]
    #[validate(max_items(100))]
    label_ids: Vec<i64>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    task: Task,
    Valid(input): Valid<TaskLabels>,
) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    actions::tasks::ensure_labels_belong(&project, &input.label_ids).await?;

    actions::tasks::relabel(&task, &input.label_ids, &user).await?;

    Ok(redirect!(tasks::show, &task).with("success", "Labels updated."))
}
