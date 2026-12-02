use std::collections::BTreeMap;

use laravel::db::{Builder, Condition};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::actions;
use crate::actions::tasks::Draft;
use crate::http::handlers::tasks;
use crate::http::resources::TaskSummary;
use crate::models::{
    Column, Label, LabelRef, Priority, Project, ProjectPolicy, Recurrence, SavedFilter, Task, User, UserRef,
};
use crate::support::calendar;

const PER_PAGE: u64 = 25;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Due {
    Overdue,
    Today,
    Week,
    #[serde(rename = "none")]
    Unscheduled,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    #[default]
    Open,
    Done,
    All,
}

/// The task list's filters. Values that don't parse are dropped rather than failing the page.
#[laravel::query]
pub struct TaskFilters {
    assignee: Option<String>,
    label: Option<i64>,
    priority: Option<Priority>,
    due: Option<Due>,
    #[validate(max_length(200))]
    q: Option<String>,
    status: Option<Status>,
}

#[laravel::input]
#[validate(authorize(ProjectPolicy::write_tasks, route("project")))]
pub struct NewTask {
    #[validate(required, max_length(200))]
    title: String,
    #[validate(max_length(20000))]
    description: Option<String>,
    column_id: Option<i64>,
    #[serde(default)]
    priority: Priority,
    assignee_id: Option<i64>,
    due_on: Option<Date>,
    #[validate(min_value(1), max_value(100_000))]
    estimate_minutes: Option<i32>,
    #[serde(default)]
    recurrence: Recurrence,
    #[serde(default)]
    #[validate(max_items(100))]
    label_ids: Vec<i64>,
}

enum AssigneeFilter {
    Me,
    Nobody,
    User(i64),
}

impl AssigneeFilter {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "me" => Some(Self::Me),
            "none" => Some(Self::Nobody),
            id => id.parse().ok().map(Self::User),
        }
    }

    fn condition(&self, user: &User) -> Condition {
        match self {
            Self::Me => Task::assignee_id.eq(user.id),
            Self::Nobody => Task::assignee_id.is_null(),
            Self::User(id) => Task::assignee_id.eq(*id),
        }
    }
}

impl TaskFilters {
    fn assignee(&self) -> Option<AssigneeFilter> {
        self.assignee.as_deref().and_then(AssigneeFilter::parse)
    }

    fn search(&self) -> Option<&str> {
        self.q.as_deref().map(str::trim).filter(|q| !q.is_empty())
    }

    fn conditions(&self, user: &User, today: Date) -> Vec<Condition> {
        let mut conditions = vec![];

        conditions.extend(self.assignee().map(|assignee| assignee.condition(user)));
        conditions.extend(self.label.map(|id| Task::labels.exists_where(Label::id.eq(id))));
        conditions.extend(self.priority.map(|priority| Task::priority.eq(priority)));
        conditions.extend(self.due.map(|due| match due {
            Due::Overdue => Task::due_on.lt(today),
            Due::Today => Task::due_on.eq(today),
            Due::Week => Task::due_on.between(today, calendar::end_of_week(today)),
            Due::Unscheduled => Task::due_on.is_null(),
        }));
        conditions.extend(
            self.search()
                .map(|q| Task::title.contains(q) | Task::description.contains(q)),
        );

        match self.status.unwrap_or_default() {
            Status::Open => conditions.push(Task::completed_at.is_null()),
            Status::Done => conditions.push(Task::completed_at.is_not_null()),
            Status::All => {}
        }

        conditions
    }

    /// The filters that took effect, as the flat map of strings that pages and saved filters use.
    fn applied(&self) -> BTreeMap<&'static str, Value> {
        let assignee = self.assignee.as_ref().filter(|_| self.assignee().is_some());

        [
            ("assignee", assignee.map(|assignee| json!(assignee))),
            ("label", self.label.map(|label| json!(label.to_string()))),
            ("priority", self.priority.map(|priority| json!(priority))),
            ("due", self.due.map(|due| json!(due))),
            ("q", self.search().map(|q| json!(q))),
            ("status", self.status.map(|status| json!(status))),
        ]
        .into_iter()
        .filter_map(|(key, value)| Some((key, value?)))
        .collect()
    }
}

impl NewTask {
    fn into_draft(self) -> Draft {
        Draft {
            title: self.title,
            description: self.description,
            priority: self.priority,
            assignee_id: self.assignee_id,
            due_on: self.due_on,
            estimate_minutes: self.estimate_minutes,
            recurrence: self.recurrence,
            label_ids: self.label_ids,
            parent_id: None,
        }
    }
}

/// The project's tasks, newest first, narrowed by the filters in the query string.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    project: Project,
    Query(filters): Query<TaskFilters>,
) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::view, &project).await?;

    let tasks = filters
        .conditions(&user, user.today())
        .into_iter()
        .fold(project.tasks(), Builder::filter)
        .with((Task::assignee, Task::labels))
        .with_count((Task::subtasks, Task::comments))
        .order_by(Task::number.desc())
        .paginate(PER_PAGE)
        .await?
        .with_query_string()
        .map(|task| TaskSummary::new(&task, &project));

    let saved_filters = SavedFilter::query()
        .filter(SavedFilter::user_id.eq(user.id) & SavedFilter::project_id.eq(project.id))
        .order_by(SavedFilter::name)
        .get()
        .await?;

    let filters = filters.applied();
    let members = UserRef::all_of(project.assignees()).await?;
    let labels = LabelRef::all_in(project.id).await?;

    Ok(inertia::render(
        "Tasks/Index",
        props! { project, tasks, filters, members, labels, saved_filters },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    let columns = project
        .columns()
        .order_by(Column::position)
        .order_by(Column::id)
        .get()
        .await?;
    let members = UserRef::all_of(project.assignees()).await?;
    let labels = LabelRef::all_in(project.id).await?;

    Ok(inertia::render(
        "Tasks/Create",
        props! { project, columns, members, labels },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    project: Project,
    Valid(input): Valid<NewTask>,
) -> laravel::Result<Redirect> {
    let columns = project.columns();
    let column = match input.column_id {
        Some(id) => columns.filter(Column::id.eq(id)).first().await?,
        None => columns.order_by(Column::position).order_by(Column::id).first().await?,
    };

    let Some(column) = column else {
        invalid!(column_id => "Choose one of the project's columns.");
    };

    if !column.is_done && !column.has_room().await? {
        invalid!(column_id => "This column has reached its WIP limit.");
    }

    tasks::ensure_assignable(&project, input.assignee_id).await?;
    tasks::ensure_labels_belong(&project, &input.label_ids).await?;

    let task = actions::tasks::create(&project, &column, &user, input.into_draft()).await?;

    Ok(redirect!(tasks::show, &task).with("success", "Task created."))
}
