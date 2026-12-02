use app::models::{Column, Label, Project, ProjectMember, Role, Task, TaskLabel, User, Visibility};
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_in, project_with_board};

fn new_project(key: &str) -> serde_json::Value {
    json!({
        "key": key,
        "name": "Website",
        "description": null,
        "visibility": "organization",
        "lead_id": null,
    })
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;

    app.get(format!("/organizations/{}/projects", project.organization_id))
        .await
        .assert_redirect_to("/login");
    app.post(format!("/organizations/{}/projects", project.organization_id))
        .inertia(new_project("WEB"))
        .await
        .assert_redirect_to("/login");
    app.get(format!("/projects/{}", project.id))
        .await
        .assert_redirect_to("/login");
    app.put(format!("/projects/{}", project.id))
        .inertia(json!({ "name": "x", "visibility": "private" }))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/projects/{}", project.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_index_lists_visible_projects_with_their_leads(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let lead = member_of(&organization, Role::Member).await?;
    let open = create!(Project::factory() { organization: &organization, lead: &lead }).await?;
    Task::factory().recycle(&open).create().await?;
    let joined = Project::factory()
        .private()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    create!(ProjectMember {
        project: &joined,
        user: &member
    })
    .await?;
    Project::factory()
        .private()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;

    app.get(format!("/organizations/{}/projects", organization.id))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Projects/Index")
        .equals("archived", false)
        .has_count("projects", 2)
        .contains(
            "projects",
            json!({
                "id": open.id,
                "organization_id": organization.id,
                "key": open.key,
                "name": open.name,
                "description": null,
                "visibility": "organization",
                "lead_id": lead.id,
                "next_task_number": 1,
                "archived_at": null,
                "created_at": open.created_at,
                "updated_at": open.updated_at,
                "open_tasks_count": 1,
                "lead": { "id": lead.id, "name": lead.name },
            }),
        );

    Ok(())
}

#[laravel::test]
async fn admins_see_private_projects_and_can_list_archived_ones(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    Project::factory()
        .private()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let archived = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;

    app.get(format!("/organizations/{}/projects", organization.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("projects", 1);

    app.get(format!("/organizations/{}/projects?archived=1", organization.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("archived", true)
        .has_count("projects", 1)
        .equals("projects.0.id", archived.id);

    Ok(())
}

#[laravel::test]
async fn outsiders_cannot_list_projects(app: Application) -> laravel::Result<()> {
    let (organization, _) = organization_with(Role::Owner).await?;

    app.get(format!("/organizations/{}/projects", organization.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn members_can_open_the_create_page(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let guest = member_of(&organization, Role::Guest).await?;

    app.get(format!("/organizations/{}/projects/create", organization.id))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Projects/Create")
        .has_count("members", 2);

    app.get(format!("/organizations/{}/projects/create", organization.id))
        .acting_as(&guest)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn creating_a_project_sets_up_its_board(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;

    let response = app
        .post(format!("/organizations/{}/projects", organization.id))
        .acting_as(&member)
        .inertia(new_project("web"))
        .await;

    let project = Project::first_where(Project::key.eq("WEB")).await?.unwrap();

    response
        .assert_redirect_to(format!("/projects/{}", project.id))
        .assert_session_has("success", "Project created.");

    assert_eq!(project.lead_id, Some(member.id));
    assert_eq!(project.next_task_number, 1);

    let columns = project.columns().order_by(Column::position).get().await?;
    let board: Vec<(&str, i32, bool)> = columns
        .iter()
        .map(|column| (column.name.as_str(), column.position, column.is_done))
        .collect();

    assert_eq!(
        board,
        [("To Do", 0, false), ("In Progress", 1, false), ("Done", 2, true)]
    );
    app.assert_database_count("project_members", 0).await;

    Ok(())
}

#[laravel::test]
async fn private_projects_include_their_creator(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let lead = member_of(&organization, Role::Admin).await?;

    app.post(format!("/organizations/{}/projects", organization.id))
        .acting_as(&member)
        .inertia(json!({
            "key": "OPS",
            "name": "Operations",
            "description": "Internal",
            "visibility": "private",
            "lead_id": lead.id,
        }))
        .await
        .assert_redirect();

    let project = Project::first_where(Project::key.eq("OPS")).await?.unwrap();

    assert_eq!(project.visibility, Visibility::Private);
    assert_eq!(project.lead_id, Some(lead.id));
    app.assert_database_has(
        "project_members",
        json!({ "project_id": project.id, "user_id": member.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn project_input_is_validated(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    create!(Project::factory() { organization: &organization, key: "WEB" }).await?;

    app.post(format!("/organizations/{}/projects", organization.id))
        .acting_as(&member)
        .from(&format!("/organizations/{}/projects/create", organization.id))
        .inertia(json!({ "key": "web", "name": "", "description": null, "visibility": "secret" }))
        .await
        .assert_redirect_back_with_errors(&["key", "name", "visibility"]);

    app.post(format!("/organizations/{}/projects", organization.id))
        .acting_as(&member)
        .from(&format!("/organizations/{}/projects/create", organization.id))
        .inertia(new_project("W3B"))
        .await
        .assert_redirect_back_with_errors(&["key"]);

    Ok(())
}

#[laravel::test]
async fn keys_only_need_to_be_unique_within_the_organization(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    create!(Project::factory() { key: "WEB" }).await?;

    app.post(format!("/organizations/{}/projects", organization.id))
        .acting_as(&member)
        .inertia(new_project("WEB"))
        .await
        .assert_redirect()
        .assert_valid(&[]);

    app.assert_database_count("projects", 2).await;

    Ok(())
}

#[laravel::test]
async fn leads_must_be_contributing_members(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let guest = member_of(&organization, Role::Guest).await?;
    let stranger = User::factory().create().await?;

    for lead in [&guest, &stranger] {
        app.post(format!("/organizations/{}/projects", organization.id))
            .acting_as(&member)
            .from(&format!("/organizations/{}/projects/create", organization.id))
            .inertia(json!({ "key": "WEB", "name": "Web", "visibility": "organization", "lead_id": lead.id }))
            .await
            .assert_redirect_back_with_errors(&["lead_id"]);
    }

    Ok(())
}

#[laravel::test]
async fn guests_cannot_create_projects(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;

    app.post(format!("/organizations/{}/projects", organization.id))
        .acting_as(&guest)
        .inertia(new_project("WEB"))
        .await
        .assert_forbidden();

    app.post(format!("/organizations/{}/projects", organization.id))
        .acting_as(&outsider().await?)
        .inertia(new_project("WEB"))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_board_shows_columns_with_their_tasks(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let assignee = member_of(&organization, Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let label = create!(Label::factory() { project: &project, name: "Bug", color: "#FF0000" }).await?;
    let task = create!(Task::factory() {
        project: &project,
        column: &columns[1],
        number: 7,
        title: "Fix login",
        assignee: &assignee,
        position: 0,
    })
    .await?;
    TaskLabel::attach(task.id, &[label.id]).await?;
    create!(Task::factory() { project: &project, column: &columns[1], parent: &task }).await?;

    let key = format!("{}-7", project.key);

    app.get(format!("/projects/{}", project.id))
        .acting_as(&guest)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Projects/Show")
        .equals("project.id", project.id)
        .equals(
            "project.organization",
            json!({ "id": organization.id, "name": organization.name }),
        )
        .has_count("columns", 3)
        .equals("columns.0.name", "To Do")
        .has_count("columns.0.tasks", 0)
        .has_count("columns.1.tasks", 1)
        .equals(
            "columns.1.tasks.0",
            json!({
                "id": task.id,
                "number": 7,
                "key": key,
                "title": "Fix login",
                "priority": "none",
                "column_id": columns[1].id,
                "assignee": { "id": assignee.id, "name": assignee.name },
                "due_on": null,
                "position": 0,
                "completed_at": null,
                "parent_id": null,
                "milestone_id": null,
                "labels": [{ "id": label.id, "name": "Bug", "color": "#FF0000" }],
                "subtasks_count": 1,
                "comments_count": 0,
            }),
        )
        .equals("labels", json!([{ "id": label.id, "name": "Bug", "color": "#FF0000" }]))
        .has_count("members", 2)
        .equals("can", json!({ "update": false, "manage": false }));

    Ok(())
}

#[laravel::test]
async fn leads_can_manage_and_members_can_write(app: Application) -> laravel::Result<()> {
    let (organization, lead) = organization_with(Role::Member).await?;
    let project = create!(Project::factory() { organization: &organization, lead: &lead }).await?;

    app.get(format!("/projects/{}", project.id))
        .acting_as(&lead)
        .await
        .assert_inertia()
        .equals("can", json!({ "update": true, "manage": true }));

    Ok(())
}

#[laravel::test]
async fn private_projects_are_hidden_from_non_members(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let admin = member_of(&organization, Role::Admin).await?;
    let project = Project::factory()
        .private()
        .for_(Project::organization, &organization)
        .create()
        .await?;

    app.get(format!("/projects/{}", project.id))
        .acting_as(&member)
        .await
        .assert_not_found();
    app.get(format!("/projects/{}", project.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();
    app.get(format!("/projects/{}", project.id))
        .acting_as(&admin)
        .await
        .assert_ok();

    create!(ProjectMember {
        project: &project,
        user: &member
    })
    .await?;

    app.get(format!("/projects/{}", project.id))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("members", 2);

    Ok(())
}

#[laravel::test]
async fn managers_can_open_the_edit_page(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let member = member_of(&organization, Role::Member).await?;
    let project = project_in(&organization).await?;

    app.get(format!("/projects/{}/edit", project.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Projects/Edit")
        .equals("project.id", project.id)
        .has_count("members", 2);

    app.get(format!("/projects/{}/edit", project.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn managers_can_update_projects_but_not_their_key(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let lead = member_of(&organization, Role::Member).await?;
    let project = project_in(&organization).await?;

    app.put(format!("/projects/{}", project.id))
        .acting_as(&admin)
        .inertia(json!({
            "key": "NEW",
            "name": "Renamed",
            "description": "Now with a description",
            "visibility": "private",
            "lead_id": lead.id,
        }))
        .await
        .assert_redirect_to(format!("/projects/{}", project.id));

    let updated = Project::find_or_fail(project.id).await?;

    assert_eq!(updated.name, "Renamed");
    assert_eq!(updated.key, project.key);
    assert_eq!(updated.visibility, Visibility::Private);
    assert_eq!(updated.lead_id, Some(lead.id));

    Ok(())
}

#[laravel::test]
async fn project_updates_are_validated(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let project = project_in(&organization).await?;
    let stranger = User::factory().create().await?;

    app.put(format!("/projects/{}", project.id))
        .acting_as(&admin)
        .from(&format!("/projects/{}/edit", project.id))
        .inertia(json!({ "name": "", "description": null, "visibility": "hidden", "lead_id": null }))
        .await
        .assert_redirect_back_with_errors(&["name", "visibility"]);

    app.put(format!("/projects/{}", project.id))
        .acting_as(&admin)
        .from(&format!("/projects/{}/edit", project.id))
        .inertia(json!({ "name": "Web", "visibility": "organization", "lead_id": stranger.id }))
        .await
        .assert_redirect_back_with_errors(&["lead_id"]);

    Ok(())
}

#[laravel::test]
async fn members_who_dont_lead_cannot_update_projects(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;

    app.put(format!("/projects/{}", project.id))
        .acting_as(&member)
        .inertia(json!({ "name": "Mine", "visibility": "organization" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn archived_projects_cannot_be_edited(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let project = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;

    app.get(format!("/projects/{}", project.id))
        .acting_as(&admin)
        .await
        .assert_ok();
    app.get(format!("/projects/{}/edit", project.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.put(format!("/projects/{}", project.id))
        .acting_as(&admin)
        .inertia(json!({ "name": "Renamed", "visibility": "organization" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_projects(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let (project, _) = project_with_board(&organization).await?;
    Task::factory().recycle(&project).create().await?;

    app.delete(format!("/projects/{}", project.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/organizations/{}/projects", organization.id));

    app.assert_model_missing(&project).await;
    app.assert_database_count("tasks", 0).await;

    Ok(())
}

#[laravel::test]
async fn leads_cannot_delete_projects(app: Application) -> laravel::Result<()> {
    let (organization, lead) = organization_with(Role::Member).await?;
    let project = create!(Project::factory() { organization: &organization, lead: &lead }).await?;

    app.delete(format!("/projects/{}", project.id))
        .acting_as(&lead)
        .await
        .assert_forbidden();
    app.delete(format!("/projects/{}", project.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    app.assert_model_exists(&project).await;

    Ok(())
}
