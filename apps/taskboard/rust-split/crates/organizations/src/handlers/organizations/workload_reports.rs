use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;
use taskboard_core::models::{Membership, Organization, OrganizationPolicy, Project, Role, Task, User, UserRef};
use taskboard_core::support::time_report;
use taskboard_core::support::workload::{self, Counts, Member, OpenTask};

#[derive(Serialize)]
struct WorkloadRow {
    user: UserRef,
    #[serde(flatten)]
    counts: Counts,
    estimate_minutes: i64,
    estimate_formatted: String,
    projects: Vec<ProjectLoad>,
}

#[derive(Serialize)]
struct ProjectLoad {
    id: i64,
    key: String,
    name: String,
    open_tasks: usize,
}

/// The open tasks, subtasks included, of the organization's active projects, for each member who
/// isn't a guest. Overdue counts in the assignee's timezone, and for unassigned tasks in the
/// viewer's.
pub async fn show(Authenticated(user): Authenticated<User>, organization: Organization) -> laravel::Result<Page> {
    user.authorize(OrganizationPolicy::manage, &organization).await?;

    let member_ids = organization
        .memberships()
        .filter(Membership::role.ne(Role::Guest))
        .select_column(Membership::user_id);
    let users = User::query().filter(User::id.is_in(member_ids)).get().await?;
    let projects: HashMap<i64, Project> = organization
        .projects()
        .filter(Project::archived_at.is_null())
        .get()
        .await?
        .into_iter()
        .map(|project| (project.id, project))
        .collect();

    let tasks: Vec<OpenTask> = Task::query()
        .filter(Task::project_id.is_in(projects.keys().copied().collect::<Vec<_>>()))
        .filter(Task::completed_at.is_null())
        .get()
        .await?
        .iter()
        .map(|task| OpenTask {
            assignee_id: task.assignee_id,
            project_id: task.project_id,
            due_on: task.due_on,
            estimate_minutes: task.estimate_minutes,
        })
        .collect();

    let members: Vec<Member> = users
        .iter()
        .map(|user| Member {
            id: user.id,
            name: user.name.clone(),
            today: user.today(),
        })
        .collect();
    let names: HashMap<i64, String> = projects
        .iter()
        .map(|(&id, project)| (id, project.name.clone()))
        .collect();
    let users: HashMap<i64, &User> = users.iter().map(|user| (user.id, user)).collect();

    let rows: Vec<WorkloadRow> = workload::rows(&members, &tasks, &names)
        .into_iter()
        .map(|row| WorkloadRow {
            user: UserRef::from(users[&row.user_id]),
            counts: row.counts,
            estimate_formatted: time_report::format(row.estimate_minutes),
            estimate_minutes: row.estimate_minutes,
            projects: row
                .projects
                .iter()
                .map(|&(id, open_tasks)| ProjectLoad {
                    id,
                    key: projects[&id].key.clone(),
                    name: projects[&id].name.clone(),
                    open_tasks,
                })
                .collect(),
        })
        .collect();
    let unassigned = workload::unassigned(&tasks, user.today());

    Ok(inertia::render(
        "Reports/Workload",
        props! { organization, rows, unassigned },
    ))
}
