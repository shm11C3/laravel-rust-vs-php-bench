use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::http::handlers::organizations::projects::PROJECT_LIMIT_REACHED;
use crate::http::handlers::projects;
use crate::models::{Organization, Project, ProjectPolicy, User};

pub async fn store(Authenticated(user): Authenticated<User>, mut project: Project) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::archive, &project).await?;

    if !project.is_archived() {
        update!(project {
            archived_at: laravel::now()
        })
        .await?;
    }

    Ok(redirect!(projects::show, &project).with("success", "Project archived."))
}

/// Restores the project, which counts against the plan's project limit again.
pub async fn destroy(Authenticated(user): Authenticated<User>, mut project: Project) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::archive, &project).await?;

    if project.is_archived() {
        let organization = Organization::find_or_fail(project.organization_id).await?;

        if !organization.has_room_for_project().await? {
            invalid!(plan => PROJECT_LIMIT_REACHED);
        }
    }

    update!(project {
        archived_at: None::<Timestamp>
    })
    .await?;

    Ok(redirect!(projects::show, &project).with("success", "Project restored."))
}
