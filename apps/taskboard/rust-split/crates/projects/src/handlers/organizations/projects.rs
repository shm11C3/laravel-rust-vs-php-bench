use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidRequest, ValidatesRequest, invalid};
use serde::Serialize;
use taskboard_core::models::{
    AuditLog, Membership, Organization, OrganizationPolicy, Project, User, UserRef, Visibility,
};
use taskboard_domain::actions;
use taskboard_http::rules::RoomForProject;

use crate::handlers::projects;

/// Why a project can't be added or restored on the organization's plan.
pub const PROJECT_LIMIT_REACHED: &str = "Your plan's project limit has been reached.";

#[laravel::query]
pub struct ProjectFilters {
    #[default]
    archived: bool,
}

#[laravel::input(fills = Project)]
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

impl ValidatesRequest for NewProject {
    /// The organization's members, not its guests, checked before the input is.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let user: User = request.user().await?.or_abort(401)?;
        let organization: Organization = request.model("organization").await?;

        user.authorize(OrganizationPolicy::create_project, &organization)
            .await?;

        Ok(true)
    }

    /// The plan must have room for another active project.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let organization: Organization = request.model("organization").await?;

        Ok(rules.field("plan", [Rule::custom(RoomForProject { organization })]))
    }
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
    input: ValidRequest<NewProject>,
) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();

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

        AuditLog::record(&request, &project, "created", project.audit_summary()).await?;

        Ok(project)
    })
    .await?;

    Ok(redirect!(projects::show, &project).with("success", "Project created."))
}
