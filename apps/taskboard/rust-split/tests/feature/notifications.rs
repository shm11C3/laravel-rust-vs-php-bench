use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::Value;
use taskboard_core::models::{Task, User, UserNotification};

use crate::support::InertiaVisit;

async fn unread_of(user: &User) -> laravel::Result<u64> {
    UserNotification::unread_count(user).await
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let notification = UserNotification::factory().create().await?;

    app.get("/notifications").await.assert_redirect_to("/login");
    app.post("/notification-reads")
        .inertia(json!({ "notification_id": null }))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/notification-reads/{}", notification.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn unread_notifications_come_first_then_the_newest(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = Task::factory().create().await?;
    let mut old_unread = create!(UserNotification::factory() { user: &user, task: &task }).await?;
    let mut read = UserNotification::factory()
        .read()
        .for_(UserNotification::user, &user)
        .create()
        .await?;
    let new_unread = UserNotification::factory()
        .for_(UserNotification::user, &user)
        .create()
        .await?;
    UserNotification::factory().create().await?;

    update!(old_unread {
        created_at: laravel::now().minus(2.days())
    })
    .await?;
    update!(read {
        created_at: laravel::now().plus(1.days())
    })
    .await?;

    let project = taskboard_core::models::Project::find_or_fail(task.project_id).await?;

    app.get("/notifications")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Notifications/Index")
        .has_count("notifications.data", 3)
        .equals("notifications.data.0.id", new_unread.id)
        .equals("notifications.data.1.id", old_unread.id)
        .equals("notifications.data.2.id", read.id)
        .equals(
            "notifications.data.1.task",
            json!({ "id": task.id, "key": task.key(&project), "title": task.title }),
        )
        .equals("notifications.data.0.task", Value::Null)
        .equals("notifications.data.1.kind", "task_assigned")
        .has("notifications.data.1.data.task_key")
        .equals("notifications.per_page", 30)
        .equals("notifications.total", 3);

    Ok(())
}

#[laravel::test]
async fn one_notification_can_be_marked_read_and_unread(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let notification = UserNotification::factory()
        .for_(UserNotification::user, &user)
        .create()
        .await?;
    let other = UserNotification::factory()
        .for_(UserNotification::user, &user)
        .create()
        .await?;

    app.post("/notification-reads")
        .acting_as(&user)
        .inertia(json!({ "notification_id": notification.id }))
        .await
        .assert_redirect_to("/notifications");

    let read_at = UserNotification::find_or_fail(notification.id).await?.read_at;

    assert!(read_at.is_some());
    assert!(UserNotification::find_or_fail(other.id).await?.read_at.is_none());

    app.post("/notification-reads")
        .acting_as(&user)
        .inertia(json!({ "notification_id": notification.id }))
        .await
        .assert_redirect();

    assert_eq!(UserNotification::find_or_fail(notification.id).await?.read_at, read_at);

    app.delete(format!("/notification-reads/{}", notification.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/notifications");

    assert_eq!(unread_of(&user).await?, 2);

    Ok(())
}

#[laravel::test]
async fn all_unread_notifications_can_be_marked_read(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let someone = User::factory().create().await?;

    UserNotification::factory()
        .count(3)
        .for_(UserNotification::user, &user)
        .create()
        .await?;
    UserNotification::factory()
        .for_(UserNotification::user, &someone)
        .create()
        .await?;

    app.post("/notification-reads")
        .acting_as(&user)
        .inertia(json!({ "notification_id": null }))
        .await
        .assert_redirect_to("/notifications");

    assert_eq!(unread_of(&user).await?, 0);
    assert_eq!(unread_of(&someone).await?, 1);

    Ok(())
}

#[laravel::test]
async fn other_peoples_notifications_are_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let theirs = UserNotification::factory().create().await?;

    app.post("/notification-reads")
        .acting_as(&user)
        .inertia(json!({ "notification_id": theirs.id }))
        .await
        .assert_not_found();
    app.post("/notification-reads")
        .acting_as(&user)
        .inertia(json!({ "notification_id": theirs.id + 1000 }))
        .await
        .assert_not_found();
    app.delete(format!("/notification-reads/{}", theirs.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    assert!(UserNotification::find_or_fail(theirs.id).await?.read_at.is_none());

    Ok(())
}

#[laravel::test]
async fn notification_ids_must_be_numbers(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/notification-reads")
        .acting_as(&user)
        .from("/notifications")
        .inertia(json!({ "notification_id": "first" }))
        .await
        .assert_redirect_back_with_errors(&["notification_id"]);

    Ok(())
}
