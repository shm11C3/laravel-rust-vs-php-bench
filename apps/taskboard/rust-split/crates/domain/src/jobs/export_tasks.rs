use laravel::db::Builder;
use laravel::mail;
use laravel::queue::{Queueable, job};
use laravel::storage;
use taskboard_core::models::{Project, Task, TaskStatus, User};
use taskboard_core::support::csv::{self, TaskRow};

use crate::mail::ExportReadyMail;

/// Writes the project's tasks, subtasks included and in number order, to a CSV file on the local
/// disk and mails it to whoever asked for it.
#[derive(Queueable)]
pub struct ExportTasks {
    pub project: Project,
    pub requester: User,
    pub status: TaskStatus,
}

#[job]
impl ExportTasks {
    async fn handle(self) -> laravel::Result<()> {
        let tasks = self
            .status
            .condition()
            .into_iter()
            .fold(self.project.tasks(), Builder::filter)
            .with((Task::column, Task::assignee, Task::labels))
            .order_by(Task::number)
            .get()
            .await?;

        let rows: Vec<TaskRow> = tasks.iter().map(|task| row(task, &self.project)).collect();
        let path = format!(
            "exports/{}-{}.csv",
            self.project.key,
            laravel::now().strftime("%Y%m%d%H%M%S")
        );

        storage::disk("local")?.put(&path, csv::document(&rows)).await?;

        mail::to(&self.requester)
            .send(ExportReadyMail::new(&self.project, &path))
            .await?;

        Ok(())
    }
}

fn row(task: &Task, project: &Project) -> TaskRow {
    let mut labels: Vec<String> = task.labels.iter().map(|label| label.name.clone()).collect();

    labels.sort();

    TaskRow {
        key: task.key(project),
        title: task.title.clone(),
        column: task.column.name.clone(),
        priority: task.priority,
        assignee: task.assignee.as_ref().map(|assignee| assignee.name.clone()),
        due_on: task.due_on,
        estimate_minutes: task.estimate_minutes,
        completed_at: task.completed_at,
        labels,
    }
}
