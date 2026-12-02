use laravel::db;
use laravel::model::create;
use taskboard_core::models::{ChecklistItem, Label, Project, Task, TaskTemplate, User};

use crate::actions::tasks::{self, Draft};

/// Adds a task from the template to the project's first column, within its WIP limit, with the
/// template's labels that still exist and its checklist, unticked and in order.
pub async fn create_task(template: &TaskTemplate, project: &Project, reporter: &User) -> laravel::Result<Task> {
    Box::pin(db::transaction(async move |_| {
        let label_ids = project
            .labels()
            .filter(Label::id.is_in(&template.label_ids.0))
            .pluck(Label::id)
            .await?;

        let draft = Draft {
            title: template.title.clone(),
            description: template.description.clone(),
            priority: template.priority,
            estimate_minutes: template.estimate_minutes,
            label_ids,
            ..Draft::default()
        };

        let task = tasks::add(project, None, reporter, draft).await?;

        for (position, body) in (0..).zip(template.checklist.iter()) {
            create!(ChecklistItem {
                task: &task,
                body,
                position,
            })
            .await?;
        }

        Ok(task)
    }))
    .await
}
