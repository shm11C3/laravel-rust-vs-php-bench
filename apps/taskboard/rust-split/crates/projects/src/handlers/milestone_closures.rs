use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use taskboard_core::models::{Milestone, Project, ProjectPolicy, User};

use crate::handlers::projects::milestones;

/// Closes the milestone. Closing it again keeps the time it was first closed.
pub async fn store(Authenticated(user): Authenticated<User>, mut milestone: Milestone) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(milestone.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    if !milestone.is_closed() {
        update!(milestone {
            closed_at: laravel::now()
        })
        .await?;
    }

    Ok(redirect!(milestones::show, &milestone).with("success", "Milestone closed."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, mut milestone: Milestone) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(milestone.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    update!(milestone {
        closed_at: None::<Timestamp>
    })
    .await?;

    Ok(redirect!(milestones::show, &milestone).with("success", "Milestone reopened."))
}
