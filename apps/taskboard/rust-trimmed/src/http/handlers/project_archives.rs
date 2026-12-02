use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::http::handlers::organizations::projects::PROJECT_LIMIT_REACHED;
use crate::http::handlers::projects;
use crate::models::{AuditLog, Organization, Project, ProjectPolicy, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut project: Project,
    request: Request,
) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::archive, &project).await?;

    if !project.is_archived() {
        db::transaction(async |_| {
            update!(project {
                archived_at: laravel::now()
            })
            .await?;

            AuditLog::record(&request, &project, "archived", project.audit_summary()).await?;

            Ok(())
        })
        .await?;
    }

    Ok(redirect!(projects::show, &project).with("success", "Project archived."))
}

/// Restores the project, which counts against the plan's project limit again.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut project: Project,
    request: Request,
) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::archive, &project).await?;

    if project.is_archived() {
        let organization = Organization::find_or_fail(project.organization_id).await?;

        if !organization.has_room_for_project().await? {
            invalid!(plan => PROJECT_LIMIT_REACHED);
        }

        db::transaction(async |_| {
            update!(project {
                archived_at: None::<Timestamp>
            })
            .await?;

            AuditLog::record(&request, &project, "unarchived", project.audit_summary()).await?;

            Ok(())
        })
        .await?;
    }

    Ok(redirect!(projects::show, &project).with("success", "Project restored."))
}
