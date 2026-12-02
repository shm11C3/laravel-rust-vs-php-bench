use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::{storage, str};
use taskboard_core::events::AttachmentUploaded;
use taskboard_core::models::{Attachment, Task, User};

const DISK: &str = "local";

/// Stores an upload as `attachments/{task}/{random}-{name}` and records it on the task.
pub async fn upload(task: &Task, uploader: &User, file: &UploadedFile) -> laravel::Result<Attachment> {
    let filename: String = file.client_name().chars().take(200).collect();
    let path = file
        .store_as(
            format!("attachments/{}", task.id),
            format!("{}-{filename}", str::random(16)),
        )
        .disk(DISK)
        .await?;
    let mime = file
        .content_type()
        .or(file.client_content_type())
        .unwrap_or("application/octet-stream")
        .to_owned();

    let attachment = create!(Attachment {
        task,
        uploader,
        filename,
        path,
        mime,
        size: i64::try_from(file.size())?,
    })
    .await?;

    AttachmentUploaded {
        attachment_id: attachment.id,
        task_id: task.id,
        project_id: task.project_id,
        user_id: uploader.id,
    }
    .dispatch()
    .await?;

    Ok(attachment)
}

pub async fn download(attachment: &Attachment) -> laravel::Result<storage::FileResponse> {
    Ok(storage::disk(DISK)?
        .download(&attachment.path)?
        .name(&attachment.filename)
        .content_type(&attachment.mime))
}

/// Deletes the attachment and then its file.
pub async fn delete(attachment: Attachment) -> laravel::Result<()> {
    let path = attachment.path.clone();

    attachment.delete().await?;

    storage::disk(DISK)?.delete(&path).await
}
