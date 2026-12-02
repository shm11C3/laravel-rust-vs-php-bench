use laravel::db::Condition;
use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Attachment, ChecklistItem, Column, Comment, Label, Project, TimeEntry, User, Watcher};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    #[default]
    None,
    Low,
    Medium,
    High,
    Urgent,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Recurrence {
    #[default]
    None,
    Daily,
    Weekly,
    Monthly,
}

/// Which tasks a list or an export covers, by completion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    #[default]
    Open,
    Done,
    All,
}

impl TaskStatus {
    /// The condition that keeps tasks of this status, or `None` for all of them.
    pub fn condition(self) -> Option<Condition> {
        match self {
            Self::Open => Some(Task::completed_at.is_null()),
            Self::Done => Some(Task::completed_at.is_not_null()),
            Self::All => None,
        }
    }
}

#[model]
pub struct Task {
    pub id: i64,
    pub project_id: i64,
    pub column_id: i64,
    pub number: i32,
    pub title: String,
    pub description: Option<String>,
    #[default]
    pub priority: Priority,
    pub assignee_id: Option<i64>,
    pub reporter_id: i64,
    pub parent_id: Option<i64>,
    pub due_on: Option<Date>,
    pub estimate_minutes: Option<i32>,
    pub position: i32,
    pub completed_at: Option<Timestamp>,
    #[default]
    pub recurrence: Recurrence,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub project: BelongsTo<Project>,
    #[belongs_to]
    pub column: BelongsTo<Column>,
    #[belongs_to(foreign_key = "assignee_id")]
    pub assignee: BelongsTo<Option<User>>,
    #[belongs_to(foreign_key = "reporter_id")]
    pub reporter: BelongsTo<User>,
    #[belongs_to(foreign_key = "parent_id")]
    pub parent: BelongsTo<Option<Task>>,
    #[has_many(foreign_key = "parent_id")]
    pub subtasks: HasMany<Task>,
    #[belongs_to_many(table = "task_labels")]
    pub labels: BelongsToMany<Label>,
    #[has_many]
    pub checklist_items: HasMany<ChecklistItem>,
    #[has_many]
    pub comments: HasMany<Comment>,
    #[has_many]
    pub attachments: HasMany<Attachment>,
    #[has_many]
    pub time_entries: HasMany<TimeEntry>,
    #[has_many]
    pub watchers: HasMany<Watcher>,
}

impl Task {
    pub fn is_open(&self) -> bool {
        self.completed_at.is_none()
    }

    pub fn is_subtask(&self) -> bool {
        self.parent_id.is_some()
    }

    /// The task's display key, such as `WEB-12`.
    pub fn key(&self, project: &Project) -> String {
        format!("{}-{}", project.key, self.number)
    }
}

#[factory(Task)]
pub struct TaskFactory;

impl TaskFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Task> {
        create!(Task {
            project: Project::factory(),
            column: Column::factory(),
            number: fake.unique().number(1..=1_000_000),
            title: fake.sentence(),
            reporter: User::factory(),
            position: 0,
        })
    }

    #[must_use]
    pub fn completed(self) -> Self {
        self.state(|task, _| task.completed_at(laravel::now()))
    }
}
