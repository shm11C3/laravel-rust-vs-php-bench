use laravel::db;
use taskboard_core::models::{Membership, Project, ProjectMember};

/// Removes a member from the organization along with their access to its private projects.
pub async fn remove(membership: Membership) -> laravel::Result<()> {
    db::transaction(async |_| {
        let projects = Project::query()
            .filter(Project::organization_id.eq(membership.organization_id))
            .select_column(Project::id);

        ProjectMember::query()
            .filter(ProjectMember::user_id.eq(membership.user_id) & ProjectMember::project_id.is_in(projects))
            .delete()
            .await?;

        membership.delete().await
    })
    .await
}
