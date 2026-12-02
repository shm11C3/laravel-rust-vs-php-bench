use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::storage::FileResponse;
use taskboard_core::models::{Attachment, Project, ProjectPolicy, Task, User};
use taskboard_domain::actions;

use crate::handlers::tasks;

#[laravel::input]
#[validate(authenticated)]
pub struct NewAttachment {
    #[validate(required, max_kilobytes(10240))]
    file: UploadedFile,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    task: Task,
    Valid(input): Valid<NewAttachment>,
) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    actions::attachments::upload(&task, &user, &input.file).await?;

    Ok(redirect!(tasks::show, &task).with("success", "File attached."))
}

/// Sends the file as a download under the name it was uploaded with.
pub async fn show(Authenticated(user): Authenticated<User>, attachment: Attachment) -> laravel::Result<FileResponse> {
    let task = Task::find_or_fail(attachment.task_id).await?;
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::view, &project).await?;

    actions::attachments::download(&attachment).await
}

pub async fn destroy(Authenticated(user): Authenticated<User>, attachment: Attachment) -> laravel::Result<Redirect> {
    let task = Task::find_or_fail(attachment.task_id).await?;
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::change_contribution, (&project, &attachment.user_id))
        .await?;

    actions::attachments::delete(attachment).await?;

    Ok(redirect!(tasks::show, &task).with("success", "Attachment deleted."))
}
