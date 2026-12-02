use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};
use serde_json::Value;
use taskboard_core::models::{Column, Membership, Organization, Project, Role, Task, User, UserNotification};

use crate::support::{organization_with, project_with_board};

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

#[laravel::test]
async fn the_dashboard_shows_my_open_work_by_due_date(app: Application) -> laravel::Result<()> {
    let (organization, user) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let private = Project::factory()
        .private()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let hidden_column = create!(Column::factory() { project: &private }).await?;
    let mine = |due_on: Option<Date>| {
        create!(Task::factory() {
            project: &project,
            column: &columns[0],
            assignee: &user,
            due_on,
            position: 0,
        })
    };

    app.travel_to("2026-12-02T12:00:00Z".parse::<Timestamp>()?);

    let undated = mine(None).await?;
    let overdue = mine(Some(date(2026, 11, 30))).await?;
    let today = mine(Some(date(2026, 12, 2))).await?;
    let sunday = mine(Some(date(2026, 12, 6))).await?;
    let next_week = mine(Some(date(2026, 12, 7))).await?;
    let mut done = mine(Some(date(2026, 12, 1))).await?;
    update!(done {
        completed_at: laravel::now()
    })
    .await?;
    create!(Task::factory() { project: &project, column: &columns[0], due_on: date(2026, 12, 1), position: 0 }).await?;
    create!(Task::factory() { project: &private, column: &hidden_column, assignee: &user, position: 0 }).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard")
        .has_count("assigned", 5)
        .equals("assigned.0.id", overdue.id)
        .equals("assigned.1.id", today.id)
        .equals("assigned.2.id", sunday.id)
        .equals("assigned.3.id", next_week.id)
        .equals("assigned.4.id", undated.id)
        .equals("assigned.0.key", overdue.key(&project))
        .equals(
            "assigned.0.project",
            json!({ "id": project.id, "key": project.key, "name": project.name }),
        )
        .has_count("overdue", 1)
        .equals("overdue.0.id", overdue.id)
        .has_count("due_this_week", 2)
        .equals("due_this_week.0.id", today.id)
        .equals("due_this_week.1.id", sunday.id);

    Ok(())
}

#[laravel::test]
async fn the_dashboard_shows_recent_notifications_and_organizations(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let zeta = create!(Organization::factory() { name: "zeta" }).await?;
    let acme = create!(Organization::factory() { name: "Acme" }).await?;

    for (organization, role) in [(&zeta, Role::Guest), (&acme, Role::Owner)] {
        create!(Membership {
            organization,
            user: &user,
            role
        })
        .await?;
    }

    let notifications = UserNotification::factory()
        .count(6)
        .for_(UserNotification::user, &user)
        .create()
        .await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("notifications", 5)
        .equals("notifications.0.id", notifications[5].id)
        .equals("notifications.0.task", Value::Null)
        .equals(
            "organizations",
            json!([
                { "id": acme.id, "name": "Acme", "role": "owner" },
                { "id": zeta.id, "name": "zeta", "role": "guest" },
            ]),
        );

    Ok(())
}
