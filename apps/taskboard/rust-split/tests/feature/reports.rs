use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use taskboard_core::models::{Project, Role, Task};

use crate::support::{member_named, organization_with, outsider, project_in};

fn at(moment: &str) -> Timestamp {
    moment.parse().unwrap()
}

#[laravel::test]
async fn only_admins_see_the_reports(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let stranger = outsider().await?;

    for report in ["workload", "cycle-time"] {
        let url = format!("/organizations/{}/reports/{report}", organization.id);

        app.get(&url).await.assert_redirect_to("/login");
        app.get(&url).acting_as(&member).await.assert_forbidden();
        app.get(&url).acting_as(&stranger).await.assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn the_workload_counts_open_tasks_per_member(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-02T12:00:00Z"));

    let (organization, admin) = organization_with(Role::Admin).await?;
    let mut ada = member_named(&organization, "Ada", Role::Member).await?;
    member_named(&organization, "Gus", Role::Guest).await?;
    let website = create!(Project::factory() { organization: &organization, key: "WEB", name: "Website" }).await?;
    let app_project = create!(Project::factory() { organization: &organization, key: "APP", name: "App" }).await?;
    let archived = Project::factory().archived().recycle(&organization).create().await?;
    update!(ada {
        timezone: "Pacific/Kiritimati"
    })
    .await?;

    for (project, due_on, estimate) in [
        (&website, Some(date(2026, 12, 2)), Some(60)),
        (&website, None, None),
        (&app_project, Some(date(2026, 12, 1)), Some(45)),
    ] {
        create!(Task::factory() {
            project,
            assignee_id: ada.id,
            due_on,
            estimate_minutes: estimate,
        })
        .await?;
    }

    create!(Task::factory().completed() { project: &website, assignee_id: ada.id }).await?;
    create!(Task::factory() { project: &archived, assignee_id: ada.id }).await?;
    create!(Task::factory() { project: &website, due_on: date(2026, 12, 1) }).await?;
    create!(Task::factory() { project: &website, due_on: date(2026, 12, 2) }).await?;

    app.get(format!("/organizations/{}/reports/workload", organization.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Reports/Workload")
        .equals("organization.id", organization.id)
        .has_count("rows", 2)
        .equals(
            "rows.0",
            json!({
                "user": { "id": ada.id, "name": "Ada" },
                "open_tasks": 3,
                "overdue_tasks": 2,
                "estimate_minutes": 105,
                "estimate_formatted": "1h 45m",
                "projects": [
                    { "id": app_project.id, "key": "APP", "name": "App", "open_tasks": 1 },
                    { "id": website.id, "key": "WEB", "name": "Website", "open_tasks": 2 },
                ],
            }),
        )
        .equals("rows.1.user.id", admin.id)
        .equals("rows.1.open_tasks", 0)
        .equals("rows.1.projects", json!([]))
        .equals("unassigned", json!({ "open_tasks": 2, "overdue_tasks": 1 }));

    Ok(())
}

#[laravel::test]
async fn cycle_times_are_summarized_per_week_and_overall(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-16T12:00:00Z"));

    let (organization, admin) = organization_with(Role::Admin).await?;
    let project = project_in(&organization).await?;
    let other = project_in(&organization).await?;

    for (project, created_at, completed_at) in [
        (&project, "2026-12-01T00:00:00Z", "2026-12-01T02:00:00Z"),
        (&project, "2026-12-01T00:00:00Z", "2026-12-02T00:00:00Z"),
        (&other, "2026-12-08T00:00:00Z", "2026-12-08T10:30:00Z"),
        (&project, "2026-11-01T00:00:00Z", "2026-11-20T23:59:00Z"),
    ] {
        create!(Task::factory() {
            project,
            created_at: at(created_at),
            completed_at: at(completed_at),
        })
        .await?;
    }

    Task::factory().recycle(&project).create().await?;

    let url = format!(
        "/organizations/{}/reports/cycle-time?from=2026-12-01&to=2026-12-16",
        organization.id
    );

    app.get(&url)
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Reports/CycleTime")
        .equals("from", "2026-12-01")
        .equals("to", "2026-12-16")
        .equals("project_id", json!(null))
        .equals(
            "weeks",
            json!([
                { "week_start": "2026-11-30", "completed": 2, "average_hours": 13.0, "median_hours": 2.0, "p90_hours": 24.0 },
                { "week_start": "2026-12-07", "completed": 1, "average_hours": 10.5, "median_hours": 10.5, "p90_hours": 10.5 },
                { "week_start": "2026-12-14", "completed": 0, "average_hours": null, "median_hours": null, "p90_hours": null },
            ]),
        )
        .equals(
            "overall",
            json!({ "completed": 3, "average_hours": 12.2, "median_hours": 10.5, "p90_hours": 24.0 }),
        )
        .has_count("projects", 2);

    app.get(format!("{url}&project_id={}", other.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("project_id", other.id)
        .equals("overall.completed", 1);

    Ok(())
}

#[laravel::test]
async fn the_cycle_time_period_defaults_to_twelve_weeks(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-16T12:00:00Z"));

    let (organization, admin) = organization_with(Role::Admin).await?;

    app.get(format!("/organizations/{}/reports/cycle-time", organization.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("from", "2026-09-24")
        .equals("to", "2026-12-16")
        .has_count("weeks", 13);

    Ok(())
}

#[laravel::test]
async fn cycle_time_filters_are_checked(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let elsewhere = Project::factory().create().await?;
    let base = format!("/organizations/{}/reports/cycle-time", organization.id);

    for (query, field) in [
        ("from=2026-12-10&to=2026-12-01", "to"),
        ("from=2025-01-01&to=2026-12-01", "to"),
        (&*format!("project_id={}", elsewhere.id), "project_id"),
    ] {
        app.get(format!("{base}?{query}"))
            .acting_as(&admin)
            .from("/dashboard")
            .await
            .assert_redirect_back_with_errors(&[field]);
    }

    Ok(())
}
