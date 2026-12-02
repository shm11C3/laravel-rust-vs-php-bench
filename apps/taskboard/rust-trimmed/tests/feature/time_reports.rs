use app::models::{Label, Project, Role, Task, TaskLabel, TimeEntry, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

use crate::support::{member_named, organization_with, outsider, project_in, project_with_board, task_in};

async fn log(user: &User, task: &Task, spent_on: Date, minutes: i32) -> laravel::Result<()> {
    create!(TimeEntry::factory() { task, user, spent_on, minutes }).await?;

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;

    app.get(format!("/projects/{}/time-report", project.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn reports_need_a_member_who_can_see_the_project(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let project = project_in(&organization).await?;

    app.get(format!("/projects/{}/time-report", project.id))
        .acting_as(&guest)
        .await
        .assert_forbidden();
    app.get(format!("/projects/{}/time-report", project.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn periods_must_run_forwards_and_stay_within_a_year(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let url = format!("/projects/{}/time-report", project.id);

    for query in ["from=2026-12-10&to=2026-12-01", "from=2025-12-01&to=2026-12-02"] {
        app.get(format!("{url}?{query}"))
            .acting_as(&member)
            .from(&url)
            .await
            .assert_redirect_back_with_errors(&["to"]);
    }

    app.get(format!("{url}?from=2025-12-02&to=2026-12-02"))
        .acting_as(&member)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn the_default_period_is_the_last_28_days(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;

    app.travel_to("2026-12-02T12:00:00Z".parse::<Timestamp>()?);

    app.get(format!("/projects/{}/time-report", project.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .component("TimeReports/Show")
        .equals("from", "2026-11-05")
        .equals("to", "2026-12-02")
        .equals("total", json!({ "minutes": 0, "formatted": "0h 0m" }))
        .has_count("by_user", 0)
        .has_count("by_label", 0)
        .has_count("by_week", 5);

    Ok(())
}

#[laravel::test]
async fn time_is_totalled_by_person_label_and_week(app: Application) -> laravel::Result<()> {
    let (organization, _) = organization_with(Role::Owner).await?;
    let ada = member_named(&organization, "Ada", Role::Member).await?;
    let grace = member_named(&organization, "Grace", Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let (other, other_columns) = project_with_board(&organization).await?;
    let bug = create!(Label::factory() { project: &project, name: "bug" }).await?;
    let ui = create!(Label::factory() { project: &project, name: "ui" }).await?;
    let both = task_in(&project, &columns[0]).await?;
    let plain = task_in(&project, &columns[1]).await?;
    let elsewhere = task_in(&other, &other_columns[0]).await?;

    TaskLabel::attach(both.id, &[bug.id, ui.id]).await?;

    log(&ada, &both, date(2026, 11, 30), 90).await?;
    log(&grace, &plain, date(2026, 12, 8), 600).await?;
    log(&ada, &plain, date(2026, 12, 9), 30).await?;
    log(&ada, &both, date(2026, 11, 20), 999).await?;
    log(&ada, &elsewhere, date(2026, 12, 1), 999).await?;

    app.get(format!(
        "/projects/{}/time-report?from=2026-11-25&to=2026-12-10",
        project.id
    ))
    .acting_as(&ada)
    .await
    .assert_ok()
    .assert_inertia()
    .component("TimeReports/Show")
    .equals("project.id", project.id)
    .equals("from", "2026-11-25")
    .equals("to", "2026-12-10")
    .equals("total", json!({ "minutes": 720, "formatted": "12h 0m" }))
    .equals(
        "by_user",
        json!([
            { "user": { "id": grace.id, "name": "Grace" }, "minutes": 600, "formatted": "10h 0m" },
            { "user": { "id": ada.id, "name": "Ada" }, "minutes": 120, "formatted": "2h 0m" },
        ]),
    )
    .equals(
        "by_label",
        json!([
            { "label": null, "minutes": 630, "formatted": "10h 30m" },
            { "label": { "id": bug.id, "name": "bug", "color": bug.color }, "minutes": 90, "formatted": "1h 30m" },
            { "label": { "id": ui.id, "name": "ui", "color": ui.color }, "minutes": 90, "formatted": "1h 30m" },
        ]),
    )
    .equals(
        "by_week",
        json!([
            { "week_start": "2026-11-23", "minutes": 0, "formatted": "0h 0m" },
            { "week_start": "2026-11-30", "minutes": 90, "formatted": "1h 30m" },
            { "week_start": "2026-12-07", "minutes": 630, "formatted": "10h 30m" },
        ]),
    );

    Ok(())
}
