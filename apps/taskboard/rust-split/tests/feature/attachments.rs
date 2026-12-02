use laravel::event;
use laravel::http::client::Attachment as Upload;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use taskboard_core::events::AttachmentUploaded;
use taskboard_core::models::{Attachment, Role, Task};

use crate::support::{member_of, organization_with, outsider, project_with_board, task_in};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let attachment = Attachment::factory().create().await?;

    app.post(format!("/tasks/{}/attachments", attachment.task_id))
        .attach("file", Upload::from_data(b"hello".to_vec(), "notes.txt"))
        .await
        .assert_redirect_to("/login");
    app.get(format!("/attachments/{}", attachment.id))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/attachments/{}", attachment.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn members_can_attach_files(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let disk = storage::fake("local")?;
    let events = event::fake();

    app.post(format!("/tasks/{}/attachments", task.id))
        .acting_as(&member)
        .attach("file", Upload::fake_image("diagram.png", 20, 20))
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    let attachment = Attachment::query()
        .filter(Attachment::task_id.eq(task.id))
        .first_or_fail()
        .await?;
    let prefix = format!("attachments/{}/", task.id);

    assert_eq!(attachment.filename, "diagram.png");
    assert_eq!(attachment.mime, "image/png");
    assert_eq!(attachment.user_id, member.id);
    assert!(attachment.size > 0);
    assert!(attachment.path.starts_with(&prefix));
    assert!(attachment.path.ends_with("-diagram.png"));
    disk.assert_exists(&attachment.path).await;
    events.assert_dispatched_where::<AttachmentUploaded>(|event| event.attachment_id == attachment.id);

    Ok(())
}

#[laravel::test]
async fn files_are_required_and_limited_to_ten_megabytes(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let _disk = storage::fake("local")?;
    let from = format!("/tasks/{}", task.id);

    app.post(format!("/tasks/{}/attachments", task.id))
        .acting_as(&member)
        .from(&from)
        .attach("file", Upload::fake("huge.bin", 10_241))
        .await
        .assert_redirect_back_with_errors(&["file"]);
    app.post(format!("/tasks/{}/attachments", task.id))
        .acting_as(&member)
        .from(&from)
        .form([("file", "")])
        .await
        .assert_redirect_back_with_errors(&["file"]);
    app.post(format!("/tasks/{}/attachments", task.id))
        .acting_as(&member)
        .attach("file", Upload::fake("limit.bin", 10_240))
        .await
        .assert_redirect()
        .assert_valid(&["file"]);

    Ok(())
}

#[laravel::test]
async fn guests_and_outsiders_cannot_attach_files(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let _disk = storage::fake("local")?;

    app.post(format!("/tasks/{}/attachments", task.id))
        .acting_as(&guest)
        .attach("file", Upload::from_data(b"hello".to_vec(), "notes.txt"))
        .await
        .assert_forbidden();
    app.post(format!("/tasks/{}/attachments", task.id))
        .acting_as(&outsider().await?)
        .attach("file", Upload::from_data(b"hello".to_vec(), "notes.txt"))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn viewers_can_download_attachments(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let disk = storage::fake("local")?;
    storage::disk("local")?
        .put("attachments/abc-report.txt", "hello")
        .await?;
    let attachment = create!(Attachment::factory() {
        task: &task,
        filename: "report.txt",
        path: "attachments/abc-report.txt",
        mime: "text/plain",
    })
    .await?;

    let response = app
        .get(format!("/attachments/{}", attachment.id))
        .acting_as(&guest)
        .await;

    response
        .assert_ok()
        .assert_download("report.txt")
        .assert_header_contains("content-type", "text/plain");
    assert_eq!(response.text(), "hello");
    disk.assert_exists("attachments/abc-report.txt").await;

    app.get(format!("/attachments/{}", attachment.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn uploaders_and_admins_can_delete_attachments(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let admin = member_of(&organization, Role::Admin).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task: Task = task_in(&project, &columns[0]).await?;
    let disk = storage::fake("local")?;
    storage::disk("local")?.put("attachments/mine.txt", "a").await?;
    storage::disk("local")?.put("attachments/theirs.txt", "b").await?;
    let mine = create!(Attachment::factory() { task: &task, uploader: &member, path: "attachments/mine.txt" }).await?;
    let theirs = create!(Attachment::factory() { task: &task, path: "attachments/theirs.txt" }).await?;

    app.delete(format!("/attachments/{}", theirs.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    app.get(format!("/tasks/{}", task.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .equals("attachments.0.can_delete", true)
        .equals("attachments.1.can_delete", false);

    app.delete(format!("/attachments/{}", mine.id))
        .acting_as(&member)
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));
    app.delete(format!("/attachments/{}", theirs.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_model_missing(&mine).await;
    app.assert_model_missing(&theirs).await;
    disk.assert_missing("attachments/mine.txt").await;
    disk.assert_missing("attachments/theirs.txt").await;

    Ok(())
}
