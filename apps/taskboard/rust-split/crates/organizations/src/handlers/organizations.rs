pub mod audit_logs;
pub mod automation_rules;
pub mod cycle_time_reports;
pub mod invitations;
pub mod memberships;
pub mod search;
pub mod webhooks;
pub mod workload_reports;

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde::Serialize;
use taskboard_core::models::{AuditLog, Membership, Organization, OrganizationPolicy, Plan, Project, Role, User};
use taskboard_core::support::changes::Changes;
use taskboard_domain::actions;

#[laravel::input]
#[validate(authorize(OrganizationPolicy::create))]
pub struct NewOrganization {
    #[validate(required, max_length(100))]
    name: String,
    plan: Option<Plan>,
}

#[laravel::input(fills = Organization)]
#[validate(authorize(OrganizationPolicy::manage, route("organization")))]
pub struct OrganizationChanges {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required)]
    plan: Plan,
}

#[derive(Serialize)]
struct OrganizationWithRole {
    #[serde(flatten)]
    organization: Organization,
    role: Role,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let mut organizations: Vec<OrganizationWithRole> = user
        .memberships()
        .with(Membership::organization)
        .get()
        .await?
        .into_iter()
        .map(|membership| OrganizationWithRole {
            role: membership.role,
            organization: (*membership.organization).clone(),
        })
        .collect();

    organizations.sort_by(|a, b| a.organization.name.cmp(&b.organization.name));

    Ok(inertia::render("Organizations/Index", props! { organizations }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(OrganizationPolicy::create, ()).await?;

    Ok(inertia::render("Organizations/Create", ()))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewOrganization>,
) -> laravel::Result<Redirect> {
    let plan = input.plan.unwrap_or(Plan::Free);
    let organization = actions::organizations::create(&user, &input.name, plan).await?;

    Ok(redirect!(show, &organization).with("success", "Organization created."))
}

pub async fn show(Authenticated(user): Authenticated<User>, organization: Organization) -> laravel::Result<Page> {
    user.authorize(OrganizationPolicy::view, &organization).await?;

    let role = organization.role_of(&user).await?.or_abort(404)?;

    let projects = Project::visible_to(organization.id, &user, role)
        .filter(Project::archived_at.is_null())
        .with_count(Project::open_tasks)
        .order_by(Project::name)
        .get()
        .await?;

    let members_count = organization.memberships().count().await?;
    let usage = organization.usage().await?;

    Ok(inertia::render(
        "Organizations/Show",
        props! { organization, role, projects, members_count, usage },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, organization: Organization) -> laravel::Result<Page> {
    user.authorize(OrganizationPolicy::manage, &organization).await?;

    Ok(inertia::render("Organizations/Edit", props! { organization }))
}

pub async fn update(
    mut organization: Organization,
    input: ValidRequest<OrganizationChanges>,
) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();
    let before = organization.clone();

    db::transaction(async |_| {
        update!(organization { ..input }).await?;

        let mut changes = Changes::default();

        changes.record("name", &before.name, &organization.name)?;
        changes.record("plan", &before.plan, &organization.plan)?;

        if !changes.is_empty() {
            AuditLog::record(&request, &organization, "updated", changes).await?;
        }

        Ok(())
    })
    .await?;

    Ok(redirect!(show, &organization).with("success", "Organization updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    organization: Organization,
) -> laravel::Result<Redirect> {
    user.authorize(OrganizationPolicy::delete, &organization).await?;

    organization.delete().await?;

    Ok(redirect!(index).with("success", "Organization deleted."))
}
