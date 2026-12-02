use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions;
use crate::actions::tasks::Draft;
use crate::http::handlers::tasks;
use crate::models::{Column, Project, ProjectPolicy, Task, User};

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
