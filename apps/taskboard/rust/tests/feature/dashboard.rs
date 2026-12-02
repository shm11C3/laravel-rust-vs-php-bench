use app::models::{User, UserNotification};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_see_the_dashboard(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_dashboard_renders_its_lists(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .has_count("assigned", 0)
        .has_count("overdue", 0)
        .has_count("due_this_week", 0)
        .has_count("notifications", 0)
        .has("organizations");

    Ok(())
}

#[laravel::test]
async fn unread_notifications_are_counted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    UserNotification::factory()
        .count(2)
        .for_(UserNotification::user, &user)
        .create()
        .await?;
    UserNotification::factory()
        .read()
        .for_(UserNotification::user, &user)
        .create()
        .await?;
    UserNotification::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("unread_notifications", 2);

    Ok(())
}
