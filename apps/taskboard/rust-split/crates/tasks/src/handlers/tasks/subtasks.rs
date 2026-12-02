use laravel::prelude::*;
use laravel::validation::invalid;
use taskboard_core::models::{Column, Project, ProjectPolicy, Task, User};
use taskboard_domain::actions;
use taskboard_domain::actions::tasks::Draft;

use crate::handlers::tasks;

#[laravel::input]
#[validate(authenticated)]
pub struct NewSubtask {
    #[validate(required, max_length(200))]
    title: String,
}

/// Adds a subtask to the end of its parent's column.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    task: Task,
    Valid(input): Valid<NewSubtask>,
) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    if task.is_subtask() {
        invalid!(parent => "Subtasks can't have subtasks of their own.");
    }

    let column = Column::find_or_fail(task.column_id).await?;

    let draft = Draft {
        title: input.title,
        parent_id: Some(task.id),
        ..Draft::default()
    };

    actions::tasks::create(&project, &column, &user, draft).await?;

    Ok(redirect!(tasks::show, &task).with("success", "Subtask added."))
}
