use laravel::db::{self, Builder};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::http::resources::{NotificationEntry, TaskSummary};
use crate::models::{LabelRef, Membership, Project, Role, Task, User, UserNotification};
use crate::support::calendar;

const ASSIGNED_LIMIT: u64 = 20;
const NOTIFICATION_LIMIT: u64 = 5;

#[derive(Serialize)]
struct DashboardTask {
    #[serde(flatten)]
    summary: TaskSummary,
    project: ProjectRef,
}

#[derive(Serialize)]
struct ProjectRef {
    id: i64,
    key: String,
    name: String,
}

#[derive(Serialize)]
struct OrganizationRole {
    id: i64,
    name: String,
    role: Role,
}

/// The user's open tasks, what's overdue and due this week, recent notifications, and
/// organizations.
#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let today = user.today();

    let assigned = dashboard_tasks(open_tasks_of(&user).limit(ASSIGNED_LIMIT)).await?;
    let overdue = dashboard_tasks(open_tasks_of(&user).filter(Task::due_on.lt(today))).await?;
    let due_this_week =
        dashboard_tasks(open_tasks_of(&user).filter(Task::due_on.between(today, calendar::end_of_week(today)))).await?;

    let notifications: Vec<NotificationEntry> = UserNotification::query()
        .filter(UserNotification::user_id.eq(user.id))
        .with(UserNotification::task.with(Task::project))
        .order_by(UserNotification::created_at.desc())
        .order_by(UserNotification::id.desc())
        .limit(NOTIFICATION_LIMIT)
        .get()
        .await?
        .into_iter()
        .map(NotificationEntry::new)
        .collect();

    let mut organizations: Vec<OrganizationRole> = user
        .memberships()
        .with(Membership::organization)
        .get()
        .await?
        .into_iter()
        .map(|membership| OrganizationRole {
            id: membership.organization.id,
            name: membership.organization.name.clone(),
            role: membership.role,
        })
        .collect();

    organizations.sort_by_cached_key(|organization| (organization.name.to_lowercase(), organization.id));

    Ok(inertia::render(
        "Dashboard",
        props! { assigned, overdue, due_this_week, notifications, organizations },
    ))
}

/// The user's unfinished tasks in projects they can see, soonest due first and undated last.
fn open_tasks_of(user: &User) -> Builder<Task> {
    let visible = Project::visible_anywhere_to(user).select_column(Project::id);

    Task::query()
        .filter(Task::assignee_id.eq(user.id) & Task::completed_at.is_null())
        .filter(Task::project_id.is_in(visible))
        .order_by(db::raw!("due_on is null"))
        .order_by(Task::due_on)
        .order_by(Task::id)
}

async fn dashboard_tasks(tasks: Builder<Task>) -> laravel::Result<Vec<DashboardTask>> {
    let tasks = tasks
        .with((Task::project, Task::assignee))
        .with_count((Task::subtasks, Task::comments))
        .get()
        .await?;
    let mut labels = LabelRef::of_tasks(tasks.iter().map(|task| task.id)).await?;

    Ok(tasks
        .iter()
        .map(|task| DashboardTask {
            summary: TaskSummary::new(task, &task.project, labels.remove(&task.id).unwrap_or_default()),
            project: ProjectRef {
                id: task.project.id,
                key: task.project.key.clone(),
                name: task.project.name.clone(),
            },
        })
        .collect())
}
