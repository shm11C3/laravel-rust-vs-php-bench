use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use taskboard_core::models::{Milestone, Project, Role, Task};

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_in, project_with_board};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let milestone = Milestone::factory().create().await?;
    let project = format!("/projects/{}/milestones", milestone.project_id);
    let path = format!("/milestones/{}", milestone.id);

    app.get(&project).await.assert_redirect_to("/login");
    app.post(&project)
        .inertia(json!({ "name": "v1" }))
        .await
        .assert_redirect_to("/login");
    app.get(&path).await.assert_redirect_to("/login");
    app.put(&path)
        .inertia(json!({ "name": "v1" }))
        .await
        .assert_redirect_to("/login");
    app.delete(&path).await.assert_redirect_to("/login");
    app.post(format!("{path}/closure")).await.assert_redirect_to("/login");
    app.delete(format!("{path}/closure")).await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_index_lists_open_milestones_first_by_due_date(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let closed =
        create!(Milestone::factory().closed() { project: &project, name: "Closed", due_on: date(2026, 1, 1) }).await?;
    let undated = create!(Milestone::factory() { project: &project, name: "Undated" }).await?;
    let late = create!(Milestone::factory() { project: &project, name: "Late", due_on: date(2026, 12, 20) }).await?;
    let soon = create!(Milestone::factory() { project: &project, name: "Soon", due_on: date(2026, 12, 10) }).await?;

    create!(Task::factory().completed() { project: &project, column: &columns[2], position: 0, milestone: &soon })
        .await?;

    for position in 0..2 {
        create!(Task::factory() { project: &project, column: &columns[0], position, milestone: &soon }).await?;
    }

    app.get(format!("/projects/{}/milestones", project.id))
        .acting_as(&guest)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Milestones/Index")
        .equals("project.id", project.id)
        .has_count("milestones", 4)
        .equals("milestones.0.id", soon.id)
        .equals("milestones.1.id", late.id)
        .equals("milestones.2.id", undated.id)
        .equals("milestones.3.id", closed.id)
        .equals("milestones.0.due_on", "2026-12-10")
        .equals("milestones.0.progress", json!({ "total": 3, "done": 1, "percent": 33 }))
        .equals("milestones.1.progress", json!({ "total": 0, "done": 0, "percent": 0 }));

    Ok(())
}

#[laravel::test]
async fn members_can_create_milestones(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;

    app.post(format!("/projects/{}/milestones", project.id))
        .acting_as(&member)
        .inertia(json!({
            "name": "Beta",
            "description": "Feature complete",
            "starts_on": "2026-12-01",
            "due_on": "2026-12-01",
        }))
        .await
        .assert_redirect_to(format!("/projects/{}/milestones", project.id));

    let milestone = Milestone::first_where(Milestone::project_id.eq(project.id))
        .await?
        .or_abort(404)?;

    assert_eq!(milestone.name, "Beta");
    assert_eq!(milestone.description.as_deref(), Some("Feature complete"));
    assert_eq!(milestone.starts_on, Some(date(2026, 12, 1)));
    assert_eq!(milestone.due_on, Some(date(2026, 12, 1)));
    assert_eq!(milestone.closed_at, None);

    Ok(())
}

#[laravel::test]
async fn milestones_need_a_unique_name_and_dates_in_order(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let other = project_in(&organization).await?;
    create!(Milestone::factory() { project: &project, name: "Beta" }).await?;
    create!(Milestone::factory() { project: &other, name: "Gamma" }).await?;
    let path = format!("/projects/{}/milestones", project.id);

    let invalid = [
        (json!({ "name": "" }), "name"),
        (json!({ "name": "x".repeat(101) }), "name"),
        (json!({ "name": "Beta" }), "name"),
        (json!({ "name": "Ok", "description": "d".repeat(2001) }), "description"),
        (json!({ "name": "Ok", "starts_on": "2026-02-30" }), "starts_on"),
        (
            json!({ "name": "Ok", "starts_on": "2026-12-02", "due_on": "2026-12-01" }),
            "due_on",
        ),
    ];

    for (body, field) in invalid {
        app.post(&path)
            .acting_as(&member)
            .from(&path)
            .inertia(body)
            .await
            .assert_redirect_back_with_errors(&[field]);
    }

    app.post(&path)
        .acting_as(&member)
        .inertia(json!({ "name": "Gamma", "due_on": "2026-12-01" }))
        .await
        .assert_redirect_to(&path);

    assert_eq!(project.milestones().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn guests_archived_projects_and_outsiders_cannot_write_milestones(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let admin = member_of(&organization, Role::Admin).await?;
    let project = project_in(&organization).await?;
    let archived = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let milestone = create!(Milestone::factory() { project: &project }).await?;
    let body = json!({ "name": "Renamed" });

    app.post(format!("/projects/{}/milestones", project.id))
        .acting_as(&guest)
        .inertia(body.clone())
        .await
        .assert_forbidden();
    app.post(format!("/projects/{}/milestones", archived.id))
        .acting_as(&admin)
        .inertia(body.clone())
        .await
        .assert_forbidden();
    app.put(format!("/milestones/{}", milestone.id))
        .acting_as(&guest)
        .inertia(body.clone())
        .await
        .assert_forbidden();
    app.delete(format!("/milestones/{}", milestone.id))
        .acting_as(&guest)
        .await
        .assert_forbidden();
    app.post(format!("/milestones/{}/closure", milestone.id))
        .acting_as(&guest)
        .await
        .assert_forbidden();

    let stranger = outsider().await?;

    app.get(format!("/projects/{}/milestones", project.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.get(format!("/milestones/{}", milestone.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.put(format!("/milestones/{}", milestone.id))
        .acting_as(&stranger)
        .inertia(body)
        .await
        .assert_not_found();

    assert_eq!(Milestone::find_or_fail(milestone.id).await?.name, milestone.name);

    Ok(())
}

#[laravel::test]
async fn private_projects_hide_their_milestones(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = Project::factory()
        .private()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let milestone = create!(Milestone::factory() { project: &project }).await?;

    app.get(format!("/milestones/{}", milestone.id))
        .acting_as(&member)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_show_page_lists_tasks_by_number_with_a_burndown(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let milestone = create!(Milestone::factory() {
        project: &project,
        starts_on: date(2026, 12, 1),
        due_on: date(2026, 12, 4),
    })
    .await?;
    let created_at: Timestamp = "2026-12-01T10:00:00Z".parse()?;
    let completed_at: Timestamp = "2026-12-02T10:00:00Z".parse()?;

    create!(Task::factory() {
        project: &project,
        column: &columns[0],
        number: 2,
        position: 0,
        milestone: &milestone,
        created_at,
    })
    .await?;
    create!(Task::factory() {
        project: &project,
        column: &columns[2],
        number: 1,
        position: 0,
        milestone: &milestone,
        created_at,
        completed_at,
    })
    .await?;
    create!(Task::factory() { project: &project, column: &columns[0], number: 3, position: 1 }).await?;

    app.travel_to("2026-12-03T12:00:00Z".parse::<Timestamp>()?);

    app.get(format!("/milestones/{}", milestone.id))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Milestones/Show")
        .equals("project.id", project.id)
        .equals("milestone.id", milestone.id)
        .equals("milestone.progress", json!({ "total": 2, "done": 1, "percent": 50 }))
        .has_count("tasks", 2)
        .equals("tasks.0.number", 1)
        .equals("tasks.1.number", 2)
        .equals("tasks.0.milestone_id", milestone.id)
        .equals(
            "burndown",
            json!([
                { "date": "2026-12-01", "remaining": 2 },
                { "date": "2026-12-02", "remaining": 1 },
                { "date": "2026-12-03", "remaining": 1 },
            ]),
        );

    Ok(())
}

#[laravel::test]
async fn the_burndown_counts_days_in_the_viewers_timezone(app: Application) -> laravel::Result<()> {
    let (organization, mut member) = organization_with(Role::Member).await?;
    update!(member { timezone: "Asia/Tokyo" }).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let milestone = create!(Milestone::factory() { project: &project }).await?;

    // 20:00 UTC on the 1st is already the 2nd in Tokyo...
    create!(Task::factory() {
        project: &project,
        column: &columns[0],
        position: 0,
        milestone: &milestone,
        created_at: "2026-12-01T20:00:00Z".parse::<Timestamp>()?,
    })
    .await?;

    app.travel_to("2026-12-02T20:00:00Z".parse::<Timestamp>()?);

    app.get(format!("/milestones/{}", milestone.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .equals(
            "burndown",
            json!([
                { "date": "2026-12-02", "remaining": 1 },
                { "date": "2026-12-03", "remaining": 1 },
            ]),
        );

    Ok(())
}

#[laravel::test]
async fn members_can_update_milestones(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let milestone = create!(Milestone::factory() { project: &project, name: "Beta" }).await?;
    create!(Milestone::factory() { project: &project, name: "Taken" }).await?;
    let path = format!("/milestones/{}", milestone.id);

    app.put(&path)
        .acting_as(&member)
        .from(&path)
        .inertia(json!({ "name": "Taken" }))
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.put(&path)
        .acting_as(&member)
        .inertia(json!({ "name": "Beta", "description": null, "starts_on": null, "due_on": "2027-01-15" }))
        .await
        .assert_redirect_to(&path);

    let milestone = Milestone::find_or_fail(milestone.id).await?;

    assert_eq!(milestone.name, "Beta");
    assert_eq!(milestone.due_on, Some(date(2027, 1, 15)));

    Ok(())
}

#[laravel::test]
async fn deleting_a_milestone_keeps_its_tasks(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let milestone = create!(Milestone::factory() { project: &project }).await?;
    let task =
        create!(Task::factory() { project: &project, column: &columns[0], position: 0, milestone: &milestone }).await?;

    app.delete(format!("/milestones/{}", milestone.id))
        .acting_as(&member)
        .await
        .assert_redirect_to(format!("/projects/{}/milestones", project.id));

    assert!(Milestone::find(milestone.id).await?.is_none());
    assert_eq!(Task::find_or_fail(task.id).await?.milestone_id, None);

    Ok(())
}

#[laravel::test]
async fn milestones_can_be_closed_and_reopened(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let milestone = create!(Milestone::factory() { project: &project }).await?;
    let closure = format!("/milestones/{}/closure", milestone.id);

    app.travel_to("2026-12-02T09:00:00Z".parse::<Timestamp>()?);

    app.post(&closure)
        .acting_as(&member)
        .await
        .assert_redirect_to(format!("/milestones/{}", milestone.id));

    let closed_at = Milestone::find_or_fail(milestone.id).await?.closed_at;

    assert_eq!(closed_at, Some("2026-12-02T09:00:00Z".parse()?));

    app.travel_to("2026-12-03T09:00:00Z".parse::<Timestamp>()?);
    app.post(&closure).acting_as(&member).await.assert_redirect();

    assert_eq!(Milestone::find_or_fail(milestone.id).await?.closed_at, closed_at);

    app.delete(&closure)
        .acting_as(&member)
        .await
        .assert_redirect_to(format!("/milestones/{}", milestone.id));

    assert_eq!(Milestone::find_or_fail(milestone.id).await?.closed_at, None);

    Ok(())
}

#[laravel::test]
async fn task_forms_offer_open_milestones(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let open = create!(Milestone::factory() { project: &project, name: "Open" }).await?;
    create!(Milestone::factory().closed() { project: &project, name: "Done" }).await?;
    let task = create!(Task::factory() { project: &project, column: &columns[0], position: 0 }).await?;
    let expected = json!([{ "id": open.id, "name": "Open" }]);

    for path in [
        format!("/projects/{}/tasks/create", project.id),
        format!("/tasks/{}", task.id),
        format!("/tasks/{}/edit", task.id),
    ] {
        app.get(&path)
            .acting_as(&member)
            .await
            .assert_inertia()
            .equals("milestones", &expected);
    }

    Ok(())
}

#[laravel::test]
async fn permissions_are_checked_before_the_input(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let project = project_in(&organization).await?;
    let milestone = create!(Milestone::factory() { project: &project }).await?;

    app.post(format!("/projects/{}/milestones", project.id))
        .acting_as(&guest)
        .inertia(json!({ "name": "" }))
        .await
        .assert_forbidden();
    app.put(format!("/milestones/{}", milestone.id))
        .acting_as(&guest)
        .inertia(json!({ "name": "" }))
        .await
        .assert_forbidden();
    app.put(format!("/milestones/{}", milestone.id))
        .acting_as(&outsider().await?)
        .inertia(json!({ "name": "" }))
        .await
        .assert_not_found();

    Ok(())
}
