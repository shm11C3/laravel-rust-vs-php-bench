//! Helpers for forms that check a project policy before their rules run, as the PHP app's form
//! requests do.

use laravel::prelude::*;
use laravel::validation::{DatabaseRules, Exists, Rule};
use taskboard_core::models::{CustomField, Milestone, Project, Task, TaskTemplate, User};

/// Who submitted the form, and the project its route works on: the one `{project}` names, or the
/// project of the milestone, template, task, or custom field another parameter names. Records the route
/// doesn't find answer `404`, and so does a route without any of them.
pub async fn submitter_and_project(request: &Request) -> laravel::Result<(User, Project)> {
    let user: User = request.user().await?.or_abort(401)?;
    let project = routed_project(request).await?;

    Ok((user, project))
}

async fn routed_project(request: &Request) -> laravel::Result<Project> {
    if request.route("project").is_some() {
        return request.model("project").await;
    }

    let project_id = if request.route("milestone").is_some() {
        request.model::<Milestone>("milestone").await?.project_id
    } else if request.route("task_template").is_some() {
        request.model::<TaskTemplate>("task_template").await?.project_id
    } else if request.route("task").is_some() {
        request.model::<Task>("task").await?.project_id
    } else if request.route("custom_field").is_some() {
        request.model::<CustomField>("custom_field").await?.project_id
    } else {
        laravel::abort!(404);
    };

    Project::find_or_fail(project_id).await
}

/// The ID of the record a route parameter names, for rules that must leave it out.
pub fn routed_id(request: &Request, parameter: &str) -> Option<i64> {
    request.route(parameter).and_then(|id| id.parse().ok())
}

/// A milestone of the project, open or closed.
pub fn milestone_of(project: &Project) -> Exists {
    Rule::exists(Milestone::id).filter(Milestone::project_id.eq(project.id))
}
