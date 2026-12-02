use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::events::CommentPosted;
use taskboard_core::models::{Ability, Comment, Project, Role, Task};

use crate::support::{BearerToken, organization_with, outsider, project_with_board, task_in, token_for};

#[laravel::test]
async fn comments_can_be_posted_through_the_api(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let token = token_for(&guest, &[Ability::Write]).await?;
    let events = event::fake();

    let response = app
        .post(format!("/api/v1/tasks/{}/comments", task.id))
        .bearer(&token)
        .json(json!({ "body": "Looks good" }))
        .await;

    let comment = Comment::first_where(Comment::task_id.eq(task.id))
        .await?
        .or_abort(404)?;

    response
        .assert_status(201)
        .assert_json_path("data.id", comment.id)
        .assert_json_path("data.body", "Looks good")
        .assert_json_path("data.user", json!({ "id": guest.id, "name": guest.name }))
        .assert_json_structure(json!({ "data": ["created_at"] }));
    events.assert_dispatched_where::<CommentPosted>(|event| event.comment_id == comment.id);

    Ok(())
}

#[laravel::test]
async fn comments_need_a_body(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let token = token_for(&member, &[Ability::Write]).await?;

    for body in [json!({}), json!({ "body": "x".repeat(10_001) })] {
        app.post(format!("/api/v1/tasks/{}/comments", task.id))
            .bearer(&token)
            .json(body)
            .await
            .assert_status(422)
            .assert_invalid(&["body"]);
    }

    assert_eq!(Comment::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn archived_and_hidden_tasks_take_no_comments(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let archived = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let task = create!(Task::factory() { project: &archived, position: 0 }).await?;

    app.post(format!("/api/v1/tasks/{}/comments", task.id))
        .bearer(&token_for(&member, &[Ability::Write]).await?)
        .json(json!({ "body": "" }))
        .await
        .assert_status(403);
    app.post(format!("/api/v1/tasks/{}/comments", task.id))
        .bearer(&token_for(&outsider().await?, &[Ability::Write]).await?)
        .json(json!({ "body": "Hi" }))
        .await
        .assert_status(404);

    Ok(())
}
