use laravel::db::Builder;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{LabelRef, Priority, Project, Task, UserRef};

/// The compact task shape that boards, lists, and the dashboard share.
#[derive(Clone, Debug, Serialize)]
pub struct TaskSummary {
    pub id: i64,
    pub number: i32,
    pub key: String,
    pub title: String,
    pub priority: Priority,
    pub column_id: i64,
    pub assignee: Option<UserRef>,
    pub due_on: Option<Date>,
    pub position: i32,
    pub completed_at: Option<Timestamp>,
    pub parent_id: Option<i64>,
    pub labels: Vec<LabelRef>,
    pub subtasks_count: u64,
    pub comments_count: u64,
}

impl TaskSummary {
    /// Runs a query for one project's tasks, loading what each summary shows.
    pub async fn load(project: &Project, tasks: Builder<Task>) -> laravel::Result<Vec<Self>> {
        let tasks = tasks
            .with((Task::assignee, Task::labels))
            .with_count((Task::subtasks, Task::comments))
            .get()
            .await?;

        Ok(tasks.iter().map(|task| Self::new(task, project)).collect())
    }

    /// Builds a summary from a task loaded with its assignee, labels, and counts.
    pub fn new(task: &Task, project: &Project) -> Self {
        Self {
            id: task.id,
            number: task.number,
            key: task.key(project),
            title: task.title.clone(),
            priority: task.priority,
            column_id: task.column_id,
            assignee: task.assignee.as_ref().map(UserRef::from),
            due_on: task.due_on,
            position: task.position,
            completed_at: task.completed_at,
            parent_id: task.parent_id,
            labels: task.labels.iter().map(LabelRef::from).collect(),
            subtasks_count: task.subtasks.count(),
            comments_count: task.comments.count(),
        }
    }
}
