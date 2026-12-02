use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;
use taskboard_core::models::{Organization, OrganizationPolicy, Project, Task, User};
use taskboard_core::support::cycle_time::{self, Completion, Summary};
use taskboard_projects::handlers::projects::time_reports;

const DEFAULT_DAYS: i64 = 84;

/// The report's period and, optionally, one of the organization's projects. Values that don't
/// parse fall back to their defaults.
#[laravel::query]
pub struct CycleTimeFilters {
    from: Option<Date>,
    to: Option<Date>,
    project_id: Option<i64>,
}

#[derive(Serialize)]
struct Week {
    week_start: Date,
    #[serde(flatten)]
    summary: Summary,
}

#[derive(Serialize)]
struct ProjectRef {
    id: i64,
    key: String,
    name: String,
}

/// How long the organization's tasks, subtasks included, took from creation to completion, for
/// those completed in the period by their UTC completion date. The period defaults to the last 12
/// weeks.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    organization: Organization,
    Query(filters): Query<CycleTimeFilters>,
) -> laravel::Result<Page> {
    user.authorize(OrganizationPolicy::manage, &organization).await?;

    let (from, to) = time_reports::period_between(filters.from, filters.to, user.today(), DEFAULT_DAYS)?;
    let project_id = filters.project_id;
    let projects = organization
        .projects()
        .order_by(Project::name)
        .order_by(Project::id)
        .get()
        .await?;

    if project_id.is_some_and(|id| !projects.iter().any(|project| project.id == id)) {
        invalid!(project_id => "The selected project id is invalid.");
    }

    let tasks = Task::query()
        .filter(Task::project_id.is_in(projects.iter().map(|project| project.id).collect::<Vec<_>>()))
        .filter(project_id.map(|id| Task::project_id.eq(id)))
        .filter(Task::completed_at.ge(from.in_tz("UTC")?.timestamp()))
        .filter(Task::completed_at.lt(to.tomorrow()?.in_tz("UTC")?.timestamp()))
        .get()
        .await?;

    let completions: Vec<Completion> = tasks
        .iter()
        .filter_map(|task| {
            let completed_at = task.completed_at?;

            Some(Completion {
                completed_on: completed_at.in_tz("UTC").ok()?.date(),
                hours: cycle_time::hours(task.created_at, completed_at),
            })
        })
        .collect();

    let weeks: Vec<Week> = cycle_time::by_week(&completions, from, to)
        .into_iter()
        .map(|(week_start, summary)| Week { week_start, summary })
        .collect();
    let hours: Vec<f64> = completions.iter().map(|completion| completion.hours).collect();
    let overall = cycle_time::summarize(&hours);
    let projects: Vec<ProjectRef> = projects
        .into_iter()
        .map(|project| ProjectRef {
            id: project.id,
            key: project.key,
            name: project.name,
        })
        .collect();

    Ok(inertia::render(
        "Reports/CycleTime",
        props! { organization, from, to, project_id, weeks, overall, projects },
    ))
}
