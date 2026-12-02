use std::collections::BTreeMap;

use laravel::db::{Builder, Condition};
use laravel::inertia::{self, Page, props};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::actions;
use crate::actions::tasks::Draft;
use crate::http::handlers::tasks;
use crate::http::resources::TaskSummary;
use crate::models::{
    Column, CustomField, CustomFieldRef, CustomFieldValue, LabelRef, Milestone, MilestoneRef, Priority, Project,
    ProjectPolicy, Recurrence, SavedFilter, Task, TaskLabel, TaskStatus, User, UserRef,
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

/// The task list's filters. Values that don't parse are dropped rather than failing the page.
#[laravel::query]
pub struct TaskFilters {
    assignee: Option<String>,
    label: Option<i64>,
    priority: Option<Priority>,
    due: Option<Due>,
    #[validate(max_length(200))]
    q: Option<String>,
    status: Option<TaskStatus>,
    /// Exact custom field values by field ID, as in `cf[3]=Large`.
    #[default]
    cf: BTreeMap<String, Option<String>>,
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
    #[validate(exists(Milestone::id, filter = Milestone::project_id.eq(route::<Project>("project"))))]
    milestone_id: Option<i64>,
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

    /// The custom field filters with a numeric ID and a value, by ID.
    fn custom_fields(&self) -> Vec<(i64, &str)> {
        let mut filters: Vec<(i64, &str)> = self
            .cf
            .iter()
            .filter(|(id, _)| id.bytes().all(|byte| byte.is_ascii_digit()))
            .filter_map(|(id, value)| {
                let value = value.as_deref().map(str::trim).filter(|value| !value.is_empty())?;

                Some((id.parse().ok()?, value))
            })
            .collect();

        filters.sort_by_key(|&(id, _)| id);

        filters
    }

    fn conditions(&self, user: &User, today: Date) -> Vec<Condition> {
        let mut conditions = vec![];

        conditions.extend(self.assignee().map(|assignee| assignee.condition(user)));
        conditions.extend(self.label.map(|id| Task::id.is_in(TaskLabel::task_ids(id))));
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

        conditions.extend(self.custom_fields().into_iter().map(|(id, value)| {
            Task::custom_field_values
                .exists_where(CustomFieldValue::custom_field_id.eq(id) & CustomFieldValue::value.eq(value))
        }));
        conditions.extend(self.status.unwrap_or_default().condition());

        conditions
    }

    /// The filters that took effect, as the flat map of strings that pages and saved filters use.
    /// Custom field filters are keyed `cf.{ID}`.
    fn applied(&self) -> BTreeMap<String, Value> {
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
        .filter_map(|(key, value)| Some((key.to_owned(), value?)))
        .chain(
            self.custom_fields()
                .into_iter()
                .map(|(id, value)| (format!("cf.{id}"), json!(value))),
        )
        .collect()
    }

    /// Whether a saved filter may store the key: one of the list's filters, or `cf.{ID}`.
    pub fn is_key(key: &str) -> bool {
        const KEYS: [&str; 6] = ["assignee", "label", "priority", "due", "q", "status"];

        KEYS.contains(&key)
            || key
                .strip_prefix("cf.")
                .is_some_and(|id| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit()))
    }
}

impl NewTask {
    /// The column the task should go in, if one was chosen, and what it starts with.
    pub fn into_parts(self) -> (Option<i64>, Draft) {
        let draft = Draft {
            title: self.title,
            description: self.description,
            priority: self.priority,
            assignee_id: self.assignee_id,
            due_on: self.due_on,
            estimate_minutes: self.estimate_minutes,
            recurrence: self.recurrence,
            label_ids: self.label_ids,
            parent_id: None,
            milestone_id: self.milestone_id,
        };

        (self.column_id, draft)
    }
}

/// One page of the project's tasks, newest first, narrowed by `filters`. The web list and the
/// API share it.
pub async fn page(project: &Project, user: &User, filters: &TaskFilters) -> laravel::Result<Paginator<TaskSummary>> {
    let tasks = filters
        .conditions(user, user.today())
        .into_iter()
        .fold(project.tasks(), Builder::filter)
        .with(Task::assignee)
        .with_count((Task::subtasks, Task::comments))
        .order_by(Task::number.desc())
        .paginate(PER_PAGE)
        .await?;
    let mut labels = LabelRef::of_tasks(tasks.items().iter().map(|task| task.id)).await?;

    Ok(tasks
        .with_query_string()
        .map(|task| TaskSummary::new(&task, project, labels.remove(&task.id).unwrap_or_default())))
}

/// The project's tasks, newest first, narrowed by the filters in the query string.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    project: Project,
    Query(filters): Query<TaskFilters>,
) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::view, &project).await?;

    let tasks = page(&project, &user, &filters).await?;

    let saved_filters = SavedFilter::query()
        .filter(SavedFilter::user_id.eq(user.id) & SavedFilter::project_id.eq(project.id))
        .order_by(SavedFilter::name)
        .get()
        .await?;

    let filters = filters.applied();
    let members = UserRef::all_of(project.assignees()).await?;
    let labels = LabelRef::all_in(project.id).await?;
    let custom_fields: Vec<CustomFieldRef> = CustomField::of_project(project.id)
        .get()
        .await?
        .iter()
        .map(CustomFieldRef::from)
        .collect();

    Ok(inertia::render(
        "Tasks/Index",
        props! { project, tasks, filters, members, labels, saved_filters, custom_fields },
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
    let milestones = MilestoneRef::open_in(project.id).await?;

    Ok(inertia::render(
        "Tasks/Create",
        props! { project, columns, members, labels, milestones },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    project: Project,
    Valid(input): Valid<NewTask>,
) -> laravel::Result<Redirect> {
    let (column_id, draft) = input.into_parts();
    let task = actions::tasks::add(&project, column_id, &user, draft).await?;

    Ok(redirect!(tasks::show, &task).with("success", "Task created."))
}
