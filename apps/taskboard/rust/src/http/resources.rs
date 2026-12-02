use laravel::db::Builder;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{LabelRef, Priority, Project, Recurrence, Task, UserRef};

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

/// The `{id, key, title}` shape that links to a task.
#[derive(Clone, Debug, Serialize)]
pub struct TaskRef {
    pub id: i64,
    pub key: String,
    pub title: String,
}

impl TaskRef {
    pub fn new(task: &Task, project: &Project) -> Self {
        Self {
            id: task.id,
            key: task.key(project),
            title: task.title.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct ColumnRef {
    pub id: i64,
    pub name: String,
}

/// Everything the task page and edit form show about the task itself.
#[derive(Clone, Debug, Serialize)]
pub struct TaskDetail {
    #[serde(flatten)]
    pub summary: TaskSummary,
    pub description: Option<String>,
    pub estimate_minutes: Option<i32>,
    pub recurrence: Recurrence,
    pub reporter: UserRef,
    pub parent: Option<TaskRef>,
    pub column: ColumnRef,
}

impl TaskDetail {
    pub async fn load(project: &Project, task_id: i64) -> laravel::Result<Self> {
        let task = Task::query()
            .with((Task::assignee, Task::labels, Task::reporter, Task::parent, Task::column))
            .with_count((Task::subtasks, Task::comments))
            .find_or_fail(task_id)
            .await?;

        Ok(Self {
            summary: TaskSummary::new(&task, project),
            description: task.description.clone(),
            estimate_minutes: task.estimate_minutes,
            recurrence: task.recurrence,
            reporter: UserRef::from(&*task.reporter),
            parent: task.parent.as_ref().map(|parent| TaskRef::new(parent, project)),
            column: ColumnRef {
                id: task.column.id,
                name: task.column.name.clone(),
            },
        })
    }
}
