use laravel::prelude::*;
use laravel::validation::invalid;
use taskboard_core::models::{Column, Project, ProjectPolicy, Task, User};
use taskboard_domain::actions;
use taskboard_projects::handlers::projects;

use crate::handlers::task_completions;

#[laravel::input]
#[validate(authenticated)]
pub struct Destination {
    #[validate(required)]
    column_id: i64,
    position: Option<u32>,
}

/// Moves a task to a column of its project, at `position` or at the column's end.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    task: Task,
    Valid(input): Valid<Destination>,
) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    let Some(column) = project.columns().filter(Column::id.eq(input.column_id)).first().await? else {
        invalid!(column_id => "Choose one of the project's columns.");
    };

    if task.is_held_back_from(&column).await? {
        invalid!(column_id => task_completions::BLOCKED);
    }

    if column.id != task.column_id && !column.has_room().await? {
        invalid!(column_id => "This column has reached its WIP limit.");
    }

    let position = input.position.map(|position| position as usize);

    actions::tasks::move_to(task, &column, position, &user).await?;

    Ok(redirect!(projects::show, &project).with("success", "Task moved."))
}
