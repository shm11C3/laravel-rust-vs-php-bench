use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use taskboard_core::models::{ChecklistItem, Project, ProjectPolicy, Task, User};
use taskboard_core::support::positions;

use crate::handlers::tasks;

#[laravel::input(fills = ChecklistItem)]
#[validate(authenticated)]
pub struct NewChecklistItem {
    #[validate(required, max_length(500))]
    body: String,
}

#[laravel::input(fills = ChecklistItem)]
#[validate(authenticated)]
pub struct ChecklistItemChanges {
    #[validate(required, max_length(500))]
    body: Sometimes<String>,
    is_done: Sometimes<bool>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    task: Task,
    Valid(input): Valid<NewChecklistItem>,
) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    let position = i32::try_from(task.checklist_items().count().await?)?;

    create!(ChecklistItem {
        task: &task,
        position,
        ..input
    })
    .await?;

    Ok(redirect!(tasks::show, &task).with("success", "Checklist item added."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut checklist_item: ChecklistItem,
    Valid(input): Valid<ChecklistItemChanges>,
) -> laravel::Result<Redirect> {
    let task = Task::find_or_fail(checklist_item.task_id).await?;
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    update!(checklist_item { ..input }).await?;

    Ok(redirect!(tasks::show, &task).with("success", "Checklist item updated."))
}

/// Removes the item and closes the gap it leaves in the checklist.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    checklist_item: ChecklistItem,
) -> laravel::Result<Redirect> {
    let task = Task::find_or_fail(checklist_item.task_id).await?;
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    let ordered = task
        .checklist_items()
        .order_by(ChecklistItem::position)
        .order_by(ChecklistItem::id)
        .pluck(ChecklistItem::id)
        .await?;
    let remaining = positions::remove(&ordered, checklist_item.id);

    checklist_item.delete().await?;

    for (position, id) in (0..).zip(remaining) {
        update!(ChecklistItem::query().filter(ChecklistItem::id.eq(id) & ChecklistItem::position.ne(position)) {
            position
        })
        .await?;
    }

    Ok(redirect!(tasks::show, &task).with("success", "Checklist item removed."))
}
