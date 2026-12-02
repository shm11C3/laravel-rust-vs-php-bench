use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;
use taskboard_core::models::{Project, ProjectPolicy, Task, TimeEntry, User, UserRef};
use taskboard_http::resources::TaskSummary;

use crate::handlers::tasks::ContributionAccess;

#[laravel::input(fills = TimeEntry)]
#[validate(authenticated)]
pub struct NewTimeEntry {
    #[validate(required)]
    spent_on: Date,
    #[validate(required, min_value(1), max_value(1440))]
    minutes: i32,
    #[validate(max_length(500))]
    note: Option<String>,
}

#[derive(Serialize)]
struct EntryRow {
    id: i64,
    spent_on: Date,
    minutes: i32,
    note: Option<String>,
    user: UserRef,
    can_delete: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Page> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::view, &project).await?;

    let access = ContributionAccess::of(&user, &project).await?;
    let entries: Vec<EntryRow> = task
        .time_entries()
        .with(TimeEntry::user)
        .order_by(TimeEntry::spent_on.desc())
        .order_by(TimeEntry::id.desc())
        .get()
        .await?
        .into_iter()
        .map(|entry| EntryRow {
            can_delete: access.allows(entry.user_id),
            user: UserRef::from(&*entry.user),
            id: entry.id,
            spent_on: entry.spent_on,
            minutes: entry.minutes,
            note: entry.note,
        })
        .collect();
    let total_minutes: i64 = entries.iter().map(|entry| i64::from(entry.minutes)).sum();
    let task = TaskSummary::load(&project, Task::query().filter(Task::id.eq(task.id)))
        .await?
        .pop()
        .or_abort(404)?;

    Ok(inertia::render(
        "TimeEntries/Index",
        props! { task, entries, total_minutes },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    task: Task,
    Valid(input): Valid<NewTimeEntry>,
) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    create!(TimeEntry {
        task: &task,
        user: &user,
        ..input
    })
    .await?;

    Ok(redirect!(index, &task).with("success", "Time logged."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, time_entry: TimeEntry) -> laravel::Result<Redirect> {
    let task = Task::find_or_fail(time_entry.task_id).await?;
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::change_contribution, (&project, &time_entry.user_id))
        .await?;

    time_entry.delete().await?;

    Ok(redirect!(index, &task).with("success", "Time entry deleted."))
}
