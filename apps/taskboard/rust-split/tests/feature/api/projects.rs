use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::models::{Ability, Column, Label, Project, Role, Task};

use crate::support::{BearerToken, member_of, organization_with, project_in, project_with_board, token_for};

#[laravel::test]
async fn the_index_lists_visible_unarchived_projects_across_organizations(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (elsewhere, _) = organization_with(Role::Owner).await?;
    create!(taskboard_core::models::Membership {
        organization: &elsewhere,
        user: &member,
        role: Role::Guest
    })
    .await?;
    let first = project_in(&organization).await?;
    let second = project_in(&elsewhere).await?;
    Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    Project::factory()
        .private()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    project_in(&taskboard_core::models::Organization::factory().create().await?).await?;
    let token = token_for(&member, &[Ability::Read]).await?;

    app.get("/api/v1/projects")
        .bearer(&token)
        .await
        .assert_ok()
        .assert_json_path("total", 2)
        .assert_json_path("per_page", 25)
        .assert_json_path("current_page", 1)
        .assert_json_path("data.0.id", first.id)
        .assert_json_path("data.0.key", &first.key)
        .assert_json_path("data.1.id", second.id)
        .assert_json_structure(json!(["links", "last_page"]));

    Ok(())
}

#[laravel::test]
async fn a_project_comes_with_its_columns_and_labels(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let bug = create!(Label::factory() { project: &project, name: "bug", color: "#FF0000" }).await?;
    let api = create!(Label::factory() { project: &project, name: "api", color: "#00FF00" }).await?;
    let token = token_for(&guest, &[Ability::Read]).await?;

    app.get(format!("/api/v1/projects/{}", project.id))
        .bearer(&token)
        .await
        .assert_ok()
        .assert_json_path("data.id", project.id)
        .assert_json_path("data.name", &project.name)
        .assert_json_path(
            "data.columns.0",
            json!({ "id": columns[0].id, "name": "To Do", "position": 0, "wip_limit": null, "is_done": false }),
        )
        .assert_json_path("data.columns.2.is_done", true)
        .assert_json_path(
            "data.labels",
            json!([
                { "id": api.id, "name": "api", "color": "#00FF00" },
                { "id": bug.id, "name": "bug", "color": "#FF0000" },
            ]),
        );

    Ok(())
}

#[laravel::test]
async fn hidden_projects_are_not_found(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let private = Project::factory()
        .private()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let foreign = Project::factory().create().await?;
    let token = token_for(&member, &[Ability::Read]).await?;

    for project in [&private, &foreign] {
        app.get(format!("/api/v1/projects/{}", project.id))
            .bearer(&token)
            .await
            .assert_status(404);
        app.get(format!("/api/v1/projects/{}/tasks", project.id))
            .bearer(&token)
            .await
            .assert_status(404);
    }

    Ok(())
}

#[laravel::test]
async fn the_task_list_matches_the_web_list(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let ada = member_of(&organization, Role::Member).await?;
    create!(Task::factory() { project: &project, column: &columns[0], number: 1, position: 0, title: "Older" }).await?;
    create!(Task::factory() {
        project: &project,
        column: &columns[0],
        number: 2,
        position: 1,
        title: "Newer",
        assignee: &ada,
    })
    .await?;
    create!(Task::factory().completed() { project: &project, column: &columns[2], number: 3, position: 0 }).await?;
    let token = token_for(&member, &[Ability::Read]).await?;

    app.get(format!("/api/v1/projects/{}/tasks", project.id))
        .bearer(&token)
        .await
        .assert_ok()
        .assert_json_path("total", 2)
        .assert_json_path("data.0.number", 2)
        .assert_json_path("data.0.key", format!("{}-2", project.key))
        .assert_json_path("data.0.assignee", json!({ "id": ada.id, "name": ada.name }))
        .assert_json_path("data.1.title", "Older");

    app.get(format!(
        "/api/v1/projects/{}/tasks?assignee={}&status=all",
        project.id, ada.id
    ))
    .bearer(&token)
    .await
    .assert_json_path("total", 1)
    .assert_json_path("data.0.title", "Newer");

    app.get(format!("/api/v1/projects/{}/tasks?status=done", project.id))
        .bearer(&token)
        .await
        .assert_json_path("total", 1)
        .assert_json_path("data.0.number", 3);

    Ok(())
}

#[laravel::test]
async fn tasks_can_be_created_through_the_api(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let token = token_for(&member, &[Ability::Write]).await?;

    let response = app
        .post(format!("/api/v1/projects/{}/tasks", project.id))
        .bearer(&token)
        .json(json!({ "title": "From the API", "priority": "high", "column_id": columns[1].id }))
        .await;

    response
        .assert_status(201)
        .assert_json_path("data.title", "From the API")
        .assert_json_path("data.priority", "high")
        .assert_json_path("data.column_id", columns[1].id)
        .assert_json_path("data.labels", json!([]));

    let task = Task::first_where(Task::project_id.eq(project.id))
        .await?
        .or_abort(404)?;

    assert_eq!(task.reporter_id, Some(member.id));
    response.assert_json_path("data.id", task.id);

    Ok(())
}

#[laravel::test]
async fn api_task_creation_follows_the_web_rules(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, _) = project_with_board(&organization).await?;
    let full = create!(Column::factory() { project: &project, position: 5, wip_limit: 0 }).await?;
    let token = token_for(&member, &[Ability::Write]).await?;
    let path = format!("/api/v1/projects/{}/tasks", project.id);

    app.post(&path)
        .bearer(&token)
        .json(json!({ "title": "" }))
        .await
        .assert_status(422)
        .assert_invalid(&["title"])
        .assert_json_structure(json!(["message", "errors"]));
    app.post(&path)
        .bearer(&token)
        .json(json!({ "title": "Too many", "column_id": full.id }))
        .await
        .assert_status(422)
        .assert_json_path("errors.column_id.0", "This column has reached its WIP limit.");

    assert_eq!(project.tasks().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn guests_and_archived_projects_cannot_take_new_tasks(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let admin = member_of(&organization, Role::Admin).await?;
    let (project, _) = project_with_board(&organization).await?;
    let archived = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;

    app.post(format!("/api/v1/projects/{}/tasks", project.id))
        .bearer(&token_for(&guest, &[Ability::Write]).await?)
        .json(json!({ "title": "" }))
        .await
        .assert_status(403);
    app.post(format!("/api/v1/projects/{}/tasks", archived.id))
        .bearer(&token_for(&admin, &[Ability::Write]).await?)
        .json(json!({ "title": "Nope" }))
        .await
        .assert_status(403);

    Ok(())
}
