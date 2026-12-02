use laravel::http::Created;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::validation::ValidatesRequest;
use serde::Serialize;
use taskboard_core::models::{Project, ProjectPolicy, Task, TimeEntry, User, UserRef};
use taskboard_http::forms;
use taskboard_http::resources::Data;

#[laravel::input(fills = TimeEntry)]
pub struct NewTimeEntry {
    #[validate(required)]
    spent_on: Date,
    #[validate(required, min_value(1), max_value(1440))]
    minutes: i32,
    #[validate(max_length(500))]
    note: Option<String>,
}

impl ValidatesRequest for NewTimeEntry {
    /// The task's writers only, checked before the input is.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let (user, project) = forms::submitter_and_project(request).await?;

        user.authorize(ProjectPolicy::write_tasks, &project).await?;

        Ok(true)
    }
}

#[derive(Serialize)]
pub struct EntryRow {
    id: i64,
    spent_on: Date,
    minutes: i32,
    note: Option<String>,
    user: UserRef,
    created_at: Timestamp,
}

impl EntryRow {
    fn new(entry: TimeEntry, user: &User) -> Self {
        Self {
            id: entry.id,
            spent_on: entry.spent_on,
            minutes: entry.minutes,
            note: entry.note,
            user: UserRef::from(user),
            created_at: entry.created_at,
        }
    }
}

#[derive(Serialize)]
pub struct EntryList {
    data: Vec<EntryRow>,
    total_minutes: i64,
}

/// Every entry, latest day first, with the total.
pub async fn index(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Json<EntryList>> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::view, &project).await?;

    let entries = task
        .time_entries()
        .with(TimeEntry::user)
        .order_by(TimeEntry::spent_on.desc())
        .order_by(TimeEntry::id.desc())
        .get()
        .await?;
    let total_minutes = entries.iter().map(|entry| i64::from(entry.minutes)).sum();
    let data = entries
        .into_iter()
        .map(|entry| {
            let user = (*entry.user).clone();

            EntryRow::new(entry, &user)
        })
        .collect();

    Ok(Json(EntryList { data, total_minutes }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    task: Task,
    Valid(input): Valid<NewTimeEntry>,
) -> laravel::Result<Created<Data<EntryRow>>> {
    let entry = create!(TimeEntry {
        task: &task,
        user: &user,
        ..input
    })
    .await?;

    Ok(Created(Data::new(EntryRow::new(entry, &user))))
}
