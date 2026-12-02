use laravel::http::UploadedFile;
use laravel::prelude::*;
use taskboard_core::models::{Project, ProjectPolicy, User};

use crate::handlers::projects::tasks;
use crate::jobs::ImportTasks;

#[laravel::input]
#[validate(authorize(ProjectPolicy::write_tasks, route("project")))]
pub struct NewImport {
    #[validate(required, file, max_kilobytes(2048), extensions("csv", "txt"))]
    file: UploadedFile,
}

/// Keeps the upload on the local disk and queues the import, which mails the requester when done.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    project: Project,
    Valid(input): Valid<NewImport>,
) -> laravel::Result<Redirect> {
    let path = input.file.store(ImportTasks::DIRECTORY).disk("local").await?;

    ImportTasks {
        project: project.clone(),
        requester: user,
        path,
    }
    .dispatch()
    .await?;

    Ok(redirect!(tasks::index, &project).with("success", "Import started. We'll email you when it's done."))
}
