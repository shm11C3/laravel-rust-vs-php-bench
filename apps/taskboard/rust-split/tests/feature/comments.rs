use laravel::event;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use taskboard_core::events::{CommentEdited, CommentPosted};
use taskboard_core::models::{Comment, Mention, Project, Role, Task, User, Watcher};

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_with_board, task_in};

async fn named(organization: &taskboard_core::models::Organization, name: &str, role: Role) -> laravel::Result<User> {
    let mut user = member_of(organization, role).await?;

    update!(user { name }).await?;

    Ok(user)
}

async fn mentions_of(comment_id: i64) -> laravel::Result<Vec<i64>> {
    let mut ids = Mention::query()
        .filter(Mention::comment_id.eq(comment_id))
        .pluck(Mention::user_id)
        .await?;

    ids.sort_unstable();

    Ok(ids)
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let comment = Comment::factory().create().await?;

    app.post(format!("/tasks/{}/comments", comment.task_id))
        .inertia(json!({ "body": "Hi" }))
        .await
        .assert_redirect_to("/login");
    app.put(format!("/comments/{}", comment.id))
        .inertia(json!({ "body": "Hi" }))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/comments/{}", comment.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn guests_can_comment_and_mention_members(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let ada = named(&organization, "Ada Lovelace", Role::Member).await?;
    let grace = named(&organization, "Grace", Role::Admin).await?;
    let stranger = outsider().await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let events = event::fake();

    app.post(format!("/tasks/{}/comments", task.id))
        .acting_as(&guest)
        .inertia(json!({
            "body": format!("@adalovelace and @GRACE, see this. Not @{}", stranger.name.replace(' ', "")),
        }))
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    let comment = Comment::query()
        .filter(Comment::task_id.eq(task.id))
        .first_or_fail()
        .await?;
    let mut expected = vec![ada.id, grace.id];

    expected.sort_unstable();

    assert_eq!(comment.user_id, guest.id);
    assert_eq!(mentions_of(comment.id).await?, expected);
    app.assert_database_has("watchers", json!({ "task_id": task.id, "user_id": guest.id }))
        .await;
    events.assert_dispatched_where::<CommentPosted>(|event| {
        let mut mentioned = event.mentioned_user_ids.clone();
        mentioned.sort_unstable();

        event.comment_id == comment.id && event.user_id == guest.id && mentioned == expected
    });

    Ok(())
}

#[laravel::test]
async fn authors_dont_mention_themselves_or_watch_twice(app: Application) -> laravel::Result<()> {
    let (organization, mut member) = organization_with(Role::Member).await?;
    update!(member { name: "Linus" }).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    Watcher::watch(task.id, member.id).await?;

    app.post(format!("/tasks/{}/comments", task.id))
        .acting_as(&member)
        .inertia(json!({ "body": "Note to self @linus" }))
        .await
        .assert_redirect();

    assert_eq!(Mention::query().count().await?, 0);
    assert_eq!(task.watchers().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn comment_bodies_are_validated(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let comment = create!(Comment::factory() { task: &task, author: &member }).await?;
    let from = format!("/tasks/{}", task.id);

    app.post(format!("/tasks/{}/comments", task.id))
        .acting_as(&member)
        .from(&from)
        .inertia(json!({ "body": "" }))
        .await
        .assert_redirect_back_with_errors(&["body"]);
    app.put(format!("/comments/{}", comment.id))
        .acting_as(&member)
        .from(&from)
        .inertia(json!({ "body": "x".repeat(10_001) }))
        .await
        .assert_redirect_back_with_errors(&["body"]);

    Ok(())
}

#[laravel::test]
async fn hidden_and_archived_projects_refuse_comments(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let private = Project::factory()
        .private()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let hidden = Task::factory().recycle(&private).create().await?;
    let archived = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let frozen = Task::factory().recycle(&archived).create().await?;

    app.post(format!("/tasks/{}/comments", hidden.id))
        .acting_as(&member)
        .inertia(json!({ "body": "Hello?" }))
        .await
        .assert_not_found();
    app.post(format!("/tasks/{}/comments", frozen.id))
        .acting_as(&member)
        .inertia(json!({ "body": "Hello?" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn authors_can_edit_comments_and_new_mentions_are_announced(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let ada = named(&organization, "Ada", Role::Member).await?;
    let grace = named(&organization, "Grace", Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let comment = create!(Comment::factory() { task: &task, author: &member, body: "@ada" }).await?;
    create!(Mention {
        comment: &comment,
        user: &ada
    })
    .await?;
    let events = event::fake();

    app.put(format!("/comments/{}", comment.id))
        .acting_as(&member)
        .inertia(json!({ "body": "Actually @grace" }))
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    let comment = Comment::find_or_fail(comment.id).await?;

    assert_eq!(comment.body, "Actually @grace");
    assert!(comment.edited_at.is_some());
    assert_eq!(mentions_of(comment.id).await?, [grace.id]);
    events.assert_dispatched_where::<CommentEdited>(|event| event.mentioned_user_ids == [grace.id]);
    events.assert_not_dispatched::<CommentPosted>();

    Ok(())
}

#[laravel::test]
async fn admins_can_change_anyones_comments_but_members_cannot(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let member = member_of(&organization, Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let comment = create!(Comment::factory() { task: &task, body: "Original" }).await?;

    app.put(format!("/comments/{}", comment.id))
        .acting_as(&member)
        .inertia(json!({ "body": "Hijacked" }))
        .await
        .assert_forbidden();
    app.delete(format!("/comments/{}", comment.id))
        .acting_as(&member)
        .await
        .assert_forbidden();
    app.put(format!("/comments/{}", comment.id))
        .acting_as(&outsider().await?)
        .inertia(json!({ "body": "Hijacked" }))
        .await
        .assert_not_found();

    app.put(format!("/comments/{}", comment.id))
        .acting_as(&admin)
        .inertia(json!({ "body": "Moderated" }))
        .await
        .assert_redirect();

    assert_eq!(Comment::find_or_fail(comment.id).await?.body, "Moderated");

    Ok(())
}

#[laravel::test]
async fn authors_can_delete_their_comments(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let comment = create!(Comment::factory() { task: &task, author: &guest }).await?;

    app.delete(format!("/comments/{}", comment.id))
        .acting_as(&guest)
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    app.assert_model_missing(&comment).await;

    Ok(())
}
