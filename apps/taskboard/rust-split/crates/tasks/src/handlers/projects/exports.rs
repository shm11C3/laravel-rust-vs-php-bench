use laravel::prelude::*;
use taskboard_core::models::{Project, ProjectPolicy, TaskStatus, User};
use taskboard_domain::jobs::ExportTasks;

use crate::handlers::projects::tasks;

#[laravel::input]
#[validate(authorize(ProjectPolicy::write_tasks, route("project")))]
pub struct NewExport {
    status: Option<TaskStatus>,
}

/// Queues a CSV export of the project's tasks, which is emailed when it's ready.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    project: Project,
    Valid(input): Valid<NewExport>,
) -> laravel::Result<Redirect> {
    let redirect = redirect!(tasks::index, &project);

    ExportTasks {
        project,
        requester: user,
        status: input.status.unwrap_or(TaskStatus::All),
    }
    .dispatch()
    .await?;

    Ok(redirect.with("success", "Export started. We'll email you the CSV when it's ready."))
}
