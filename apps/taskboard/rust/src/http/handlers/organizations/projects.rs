use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions;
use crate::http::handlers::projects;
use crate::models::{Membership, Organization, OrganizationPolicy, Project, User, UserRef, Visibility};

#[laravel::query]
pub struct ProjectFilters {
    #[default]
    archived: bool,
}

#[laravel::input(fills = Project)]
#[validate(authorize(OrganizationPolicy::create_project, route("organization")))]
pub struct NewProject {
    #[transform(uppercase)]
    #[validate(
        required,
        regex(r"\A[A-Z]{2,6}\z"),
        unique(Project::key, filter = Project::organization_id.eq(route::<Organization>("organization"))),
    )]
    key: String,
    #[validate(required, max_length(100))]
    name: String,
    #[validate(max_length(5000))]
    description: Option<String>,
    #[validate(required)]
    visibility: Visibility,
    #[fill(skip)]
    lead_id: Option<i64>,
}

#[derive(Serialize)]
struct ProjectListItem {
    #[serde(flatten)]
    project: Project,
    lead: Option<UserRef>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    organization: Organization,
    Query(filters): Query<ProjectFilters>,
) -> laravel::Result<Page> {
    user.authorize(OrganizationPolicy::view, &organization).await?;

    let role = organization.role_of(&user).await?.or_abort(404)?;
    let archived = filters.archived;

    let projects = Project::visible_to(organization.id, &user, role)
        .filter(if archived {
            Project::archived_at.is_not_null()
        } else {
            Project::archived_at.is_null()
        })
        .with_count(Project::open_tasks)
        .order_by(Project::name)
        .get()
        .await?;

    let leads = UserRef::find_many(projects.iter().filter_map(|project| project.lead_id)).await?;

    let projects: Vec<ProjectListItem> = projects
        .into_iter()
        .map(|project| ProjectListItem {
            lead: project.lead_id.and_then(|id| leads.get(&id).cloned()),
            project,
        })
        .collect();

    Ok(inertia::render(
        "Projects/Index",
        props! { organization, projects, archived },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>, organization: Organization) -> laravel::Result<Page> {
    user.authorize(OrganizationPolicy::create_project, &organization)
        .await?;

    let members = UserRef::members_of(organization.id).await?;

    Ok(inertia::render("Projects/Create", props! { organization, members }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    organization: Organization,
    Valid(input): Valid<NewProject>,
) -> laravel::Result<Redirect> {
    if let Some(lead_id) = input.lead_id
        && !Membership::is_contributor(organization.id, lead_id).await?
    {
        invalid!(lead_id => "The lead must be a member of the organization.");
    }

    let project = db::transaction(async |_| {
        let project = create!(Project {
            organization: &organization,
            lead_id: input.lead_id.unwrap_or(user.id),
            ..&input
        })
        .await?;

        actions::projects::set_up(&project, &user).await?;

        Ok(project)
    })
    .await?;

    Ok(redirect!(projects::show, &project).with("success", "Project created."))
}
