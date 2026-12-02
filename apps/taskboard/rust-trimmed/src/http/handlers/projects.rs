pub mod activities;
pub mod columns;
pub mod custom_fields;
pub mod exports;
pub mod imports;
pub mod labels;
pub mod members;
pub mod milestones;
pub mod saved_filters;
pub mod tasks;
pub mod templates;
pub mod time_reports;

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::http::handlers::organizations;
use crate::http::resources::TaskSummary;
use crate::models::{
    AuditLog, Column, LabelRef, Membership, Organization, Project, ProjectPolicy, Task, User, UserRef, Visibility,
};

#[laravel::input(fills = Project)]
#[validate(authorize(ProjectPolicy::update, route("project")))]
pub struct ProjectChanges {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(max_length(5000))]
    description: Option<String>,
    #[validate(required)]
    visibility: Visibility,
    lead_id: Option<i64>,
}

#[derive(Serialize)]
struct ProjectWithOrganization {
    #[serde(flatten)]
    project: Project,
    organization: OrganizationRef,
}

#[derive(Serialize)]
struct OrganizationRef {
    id: i64,
    name: String,
}

#[derive(Serialize)]
struct BoardColumn {
    id: i64,
    name: String,
    position: i32,
    wip_limit: Option<i32>,
    is_done: bool,
    tasks: Vec<TaskSummary>,
}

#[derive(Serialize)]
struct Abilities {
    update: bool,
    manage: bool,
}

/// The project's board: each column with its top-level tasks in order.
pub async fn show(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::view, &project).await?;

    let organization = Organization::find_or_fail(project.organization_id).await?;

    let mut tasks = TaskSummary::load(
        &project,
        project
            .tasks()
            .filter(Task::parent_id.is_null())
            .order_by(Task::position)
            .order_by(Task::id),
    )
    .await?;

    let columns: Vec<BoardColumn> = project
        .columns()
        .order_by(Column::position)
        .get()
        .await?
        .into_iter()
        .map(|column| BoardColumn {
            tasks: take_tasks_in(&mut tasks, column.id),
            id: column.id,
            name: column.name,
            position: column.position,
            wip_limit: column.wip_limit,
            is_done: column.is_done,
        })
        .collect();

    let labels = LabelRef::all_in(project.id).await?;
    let members = UserRef::all_of(project.viewers()).await?;

    let can = Abilities {
        update: user.can(ProjectPolicy::write_tasks, &project).await?,
        manage: user.can(ProjectPolicy::archive, &project).await?,
    };

    let project = ProjectWithOrganization {
        project,
        organization: OrganizationRef {
            id: organization.id,
            name: organization.name,
        },
    };

    Ok(inertia::render(
        "Projects/Show",
        props! { project, columns, labels, members, can },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::update, &project).await?;

    let members = UserRef::members_of(project.organization_id).await?;

    Ok(inertia::render("Projects/Edit", props! { project, members }))
}

pub async fn update(mut project: Project, Valid(input): Valid<ProjectChanges>) -> laravel::Result<Redirect> {
    if let Some(lead_id) = input.lead_id
        && !Membership::is_contributor(project.organization_id, lead_id).await?
    {
        invalid!(lead_id => "The lead must be a member of the organization.");
    }

    update!(project { ..input }).await?;

    Ok(redirect!(show, &project).with("success", "Project updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    project: Project,
    request: Request,
) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::delete, &project).await?;

    let organization_id = project.organization_id;

    Box::pin(db::transaction(async |_| {
        AuditLog::record(&request, &project, "deleted", project.audit_summary()).await?;

        project.delete().await
    }))
    .await?;

    Ok(redirect!(organizations::projects::index, organization_id).with("success", "Project deleted."))
}

fn take_tasks_in(tasks: &mut Vec<TaskSummary>, column_id: i64) -> Vec<TaskSummary> {
    let (in_column, rest) = std::mem::take(tasks)
        .into_iter()
        .partition(|task| task.column_id == column_id);

    *tasks = rest;

    in_column
}
