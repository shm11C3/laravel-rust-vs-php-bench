use laravel::db::Builder;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{Activity, ActivityKind, LabelRef, Priority, Project, Recurrence, Task, UserNotification, UserRef};
use crate::models::{NotificationData, NotificationKind};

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

/// An activity log entry as the task page and the project's activity feed show it.
#[derive(Clone, Debug, Serialize)]
pub struct ActivityEntry {
    pub id: i64,
    pub kind: ActivityKind,
    pub properties: serde_json::Value,
    pub created_at: Timestamp,
    pub user: UserRef,
    pub task: Option<TaskRef>,
}

impl ActivityEntry {
    /// Builds an entry from an activity loaded with its user and, if it has one, its task.
    pub fn new(activity: &Activity, project: &Project) -> Self {
        Self {
            id: activity.id,
            kind: activity.kind,
            properties: activity.properties.clone(),
            created_at: activity.created_at,
            user: UserRef::from(&*activity.user),
            task: activity.task.as_ref().map(|task| TaskRef::new(task, project)),
        }
    }
}

/// A notification as the notification list and the dashboard show it.
#[derive(Clone, Debug, Serialize)]
pub struct NotificationEntry {
    pub id: i64,
    pub kind: NotificationKind,
    pub data: NotificationData,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub task: Option<TaskRef>,
}

impl NotificationEntry {
    /// Builds an entry from a notification loaded with its task and the task's project.
    pub fn new(notification: UserNotification) -> Self {
        let task = notification.task.as_ref().map(|task| TaskRef::new(task, &task.project));

        Self {
            id: notification.id,
            kind: notification.kind,
            data: notification.data,
            read_at: notification.read_at,
            created_at: notification.created_at,
            task,
        }
    }
}
