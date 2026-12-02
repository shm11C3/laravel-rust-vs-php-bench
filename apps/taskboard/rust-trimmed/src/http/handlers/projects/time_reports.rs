use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{Label, LabelRef, Project, ProjectPolicy, Task, TimeEntry, User, UserRef};
use crate::support::time_report::{self, Entry};

const DEFAULT_DAYS: i64 = 28;
const MAX_DAYS: i32 = 366;

/// The report's period. Dates that don't parse fall back to the default period.
#[laravel::query]
pub struct Period {
    from: Option<Date>,
    to: Option<Date>,
}

#[derive(Serialize)]
struct Duration {
    minutes: i64,
    formatted: String,
}

impl From<i64> for Duration {
    fn from(minutes: i64) -> Self {
        Self {
            minutes,
            formatted: time_report::format(minutes),
        }
    }
}

#[derive(Serialize)]
struct UserTotal {
    user: UserRef,
    #[serde(flatten)]
    duration: Duration,
}

#[derive(Serialize)]
struct LabelTotal {
    label: Option<LabelRef>,
    #[serde(flatten)]
    duration: Duration,
}

#[derive(Serialize)]
struct WeekTotal {
    week_start: Date,
    #[serde(flatten)]
    duration: Duration,
}

/// Time logged on the project's tasks in the period, by person, by label, and by week. By
/// default the period is the 28 days ending today, and it may span at most 366 days.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    project: Project,
    Query(period): Query<Period>,
) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::view_reports, &project).await?;

    let (from, to) = period_between(period.from, period.to, user.today(), DEFAULT_DAYS)?;

    let entries = TimeEntry::query()
        .filter(TimeEntry::task_id.is_in(project.tasks().select_column(Task::id)))
        .filter(TimeEntry::spent_on.between(from, to))
        .get()
        .await?;
    let task_labels = LabelRef::of_tasks(entries.iter().map(|entry| entry.task_id)).await?;

    let entries: Vec<Entry> = entries
        .iter()
        .map(|entry| Entry {
            user_id: entry.user_id,
            label_ids: task_labels
                .get(&entry.task_id)
                .map(|labels| labels.iter().map(|label| label.id).collect())
                .unwrap_or_default(),
            spent_on: entry.spent_on,
            minutes: i64::from(entry.minutes),
        })
        .collect();

    let users = UserRef::find_many(entries.iter().map(|entry| entry.user_id)).await?;
    let labels: HashMap<i64, LabelRef> = project
        .labels()
        .get()
        .await?
        .iter()
        .map(|label: &Label| (label.id, LabelRef::from(label)))
        .collect();

    let total = Duration::from(time_report::total(&entries));
    let by_user: Vec<UserTotal> = time_report::by_user(&entries)
        .into_iter()
        .filter_map(|(user_id, minutes)| {
            Some(UserTotal {
                user: users.get(&user_id)?.clone(),
                duration: minutes.into(),
            })
        })
        .collect();
    let by_label: Vec<LabelTotal> = time_report::by_label(&entries)
        .into_iter()
        .map(|(label_id, minutes)| LabelTotal {
            label: label_id.and_then(|id| labels.get(&id).cloned()),
            duration: minutes.into(),
        })
        .collect();
    let by_week: Vec<WeekTotal> = time_report::by_week(&entries, from, to)
        .into_iter()
        .map(|(week_start, minutes)| WeekTotal {
            week_start,
            duration: minutes.into(),
        })
        .collect();

    Ok(inertia::render(
        "TimeReports/Show",
        props! { project, from, to, total, by_user, by_label, by_week },
    ))
}

/// A report's period: `to` defaults to `today`, and `from` to `default_days` days ending on `to`.
/// Both ends count, and the period may span at most 366 days.
pub fn period_between(
    from: Option<Date>,
    to: Option<Date>,
    today: Date,
    default_days: i64,
) -> laravel::Result<(Date, Date)> {
    let to = to.unwrap_or(today);
    let from = match from {
        Some(from) => from,
        None => to.checked_sub((default_days - 1).days())?,
    };

    if to < from {
        invalid!(to => "The end date must not be before the start date.");
    }

    if from.until(to)?.get_days() + 1 > MAX_DAYS {
        invalid!(to => format!("The period cannot be longer than {MAX_DAYS} days."));
    }

    Ok((from, to))
}
