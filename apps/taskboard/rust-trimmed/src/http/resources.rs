use std::collections::HashMap;

use laravel::db::Builder;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{
    Activity, ActivityKind, CustomField, CustomFieldRef, LabelRef, Milestone, NotificationData, NotificationKind,
    Priority, Project, Recurrence, Task, TaskDependency, User, UserNotification, UserRef,
};
use crate::support::milestones::Progress;

/// The `{data: ...}` envelope the JSON API wraps single records in.
#[derive(Clone, Debug, Serialize)]
pub struct Data<T> {
    pub data: T,
}

impl<T> Data<T> {
    pub fn new(data: T) -> Self {
        Self { data }
    }
}

/// The signed-in user as the shared props and the profile page show them.
#[derive(Clone, Debug, Serialize)]
pub struct UserProfile {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub timezone: String,
    pub email_verified_at: Option<Timestamp>,
}

impl From<&User> for UserProfile {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            timezone: user.timezone.clone(),
            email_verified_at: user.email_verified_at,
        }
    }
}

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
    pub milestone_id: Option<i64>,
    pub labels: Vec<LabelRef>,
    pub subtasks_count: u64,
    pub comments_count: u64,
}

impl TaskSummary {
    /// Runs a query for one project's tasks, loading what each summary shows.
    pub async fn load(project: &Project, tasks: Builder<Task>) -> laravel::Result<Vec<Self>> {
        let tasks = tasks
            .with(Task::assignee)
            .with_count((Task::subtasks, Task::comments))
            .get()
            .await?;
        let mut labels = LabelRef::of_tasks(tasks.iter().map(|task| task.id)).await?;

        Ok(tasks
            .iter()
            .map(|task| Self::new(task, project, labels.remove(&task.id).unwrap_or_default()))
            .collect())
    }

    /// Builds a summary from a task loaded with its assignee and counts, and its labels.
    pub fn new(task: &Task, project: &Project, labels: Vec<LabelRef>) -> Self {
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
            milestone_id: task.milestone_id,
            labels,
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

/// A task on the other side of a dependency, with enough to tell whether it still blocks.
#[derive(Clone, Debug, Serialize)]
pub struct DependencyTask {
    #[serde(flatten)]
    pub task: TaskRef,
    pub completed_at: Option<Timestamp>,
}

/// One edge of the dependency graph as the task page shows it. `id` is the dependency's, so the
/// page can remove it; `task` is the task at its other end.
#[derive(Clone, Debug, Serialize)]
pub struct DependencyEntry {
    pub id: i64,
    pub task: DependencyTask,
}

impl DependencyEntry {
    /// The task's blockers, or the tasks it blocks, by dependency ID.
    pub async fn load(task: &Task, project: &Project, blocking: bool) -> laravel::Result<Vec<Self>> {
        let dependencies = if blocking {
            task.dependents().with(TaskDependency::task)
        } else {
            task.dependencies().with(TaskDependency::blocker)
        };

        let dependencies = dependencies.order_by(TaskDependency::id).get().await?;

        Ok(dependencies
            .iter()
            .map(|dependency| {
                let other = if blocking {
                    &*dependency.task
                } else {
                    &*dependency.blocker
                };

                Self {
                    id: dependency.id,
                    task: DependencyTask {
                        task: TaskRef::new(other, project),
                        completed_at: other.completed_at,
                    },
                }
            })
            .collect())
    }
}

/// A milestone with every column and its progress.
#[derive(Clone, Debug, Serialize)]
pub struct MilestoneEntry {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub description: Option<String>,
    pub starts_on: Option<Date>,
    pub due_on: Option<Date>,
    pub closed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub progress: Progress,
}

impl MilestoneEntry {
    /// Builds an entry from a milestone loaded with its task counts.
    pub fn new(milestone: Milestone) -> Self {
        let progress = Progress::of(milestone.tasks.count(), milestone.done_tasks.count());

        Self {
            id: milestone.id,
            project_id: milestone.project_id,
            name: milestone.name,
            description: milestone.description,
            starts_on: milestone.starts_on,
            due_on: milestone.due_on,
            closed_at: milestone.closed_at,
            created_at: milestone.created_at,
            updated_at: milestone.updated_at,
            progress,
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
    /// `None` once the reporter has deleted their account.
    pub reporter: Option<UserRef>,
    pub parent: Option<TaskRef>,
    pub column: ColumnRef,
    pub custom_fields: Vec<CustomFieldEntry>,
}

impl TaskDetail {
    pub async fn load(project: &Project, task_id: i64) -> laravel::Result<Self> {
        let task = Task::query()
            .with((Task::assignee, Task::reporter, Task::parent, Task::column))
            .with_count((Task::subtasks, Task::comments))
            .find_or_fail(task_id)
            .await?;
        let labels = LabelRef::of_tasks([task.id])
            .await?
            .remove(&task.id)
            .unwrap_or_default();

        Ok(Self {
            summary: TaskSummary::new(&task, project, labels),
            description: task.description.clone(),
            estimate_minutes: task.estimate_minutes,
            recurrence: task.recurrence,
            reporter: task.reporter.as_ref().map(UserRef::from),
            parent: task.parent.as_ref().map(|parent| TaskRef::new(parent, project)),
            column: ColumnRef {
                id: task.column.id,
                name: task.column.name.clone(),
            },
            custom_fields: CustomFieldEntry::load(&task).await?,
        })
    }
}

/// One of the project's custom fields with the task's value, `None` when it has none.
#[derive(Clone, Debug, Serialize)]
pub struct CustomFieldEntry {
    #[serde(flatten)]
    pub field: CustomFieldRef,
    pub required: bool,
    pub value: Option<String>,
}

impl CustomFieldEntry {
    /// The project's fields in order, each with the task's value.
    pub async fn load(task: &Task) -> laravel::Result<Vec<Self>> {
        let fields = CustomField::of_project(task.project_id).get().await?;
        let mut values: HashMap<i64, String> = task
            .custom_field_values()
            .get()
            .await?
            .into_iter()
            .map(|value| (value.custom_field_id, value.value))
            .collect();

        Ok(fields
            .iter()
            .map(|field| Self {
                field: CustomFieldRef::from(field),
                required: field.required,
                value: values.remove(&field.id),
            })
            .collect())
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
