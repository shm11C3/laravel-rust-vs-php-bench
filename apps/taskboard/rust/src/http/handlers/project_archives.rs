use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::http::handlers::projects;
use crate::models::{Project, ProjectPolicy, User};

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

pub async fn destroy(Authenticated(user): Authenticated<User>, mut project: Project) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::archive, &project).await?;

    update!(project {
        archived_at: None::<Timestamp>
    })
    .await?;

    Ok(redirect!(projects::show, &project).with("success", "Project restored."))
}
