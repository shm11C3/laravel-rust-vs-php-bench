use laravel::db::Json;
use laravel::event;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use taskboard_core::events::TaskCreated;
use taskboard_core::models::{ChecklistItem, Column, Label, Priority, Project, Role, Task, TaskTemplate};

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_in, project_with_board};

fn template(name: &str) -> serde_json::Value {
    json!({
        "name": name,
        "title": "Weekly report",
        "description": null,
        "priority": "medium",
        "estimate_minutes": 30,
        "label_ids": [],
        "checklist": [],
    })
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let template = TaskTemplate::factory().create().await?;
    let project = format!("/projects/{}/templates", template.project_id);
    let path = format!("/templates/{}", template.id);

    app.get(&project).await.assert_redirect_to("/login");
    app.post(&project)
        .inertia(self::template("x"))
        .await
        .assert_redirect_to("/login");
    app.put(&path)
        .inertia(self::template("x"))
        .await
        .assert_redirect_to("/login");
    app.delete(&path).await.assert_redirect_to("/login");
    app.post(format!("{path}/tasks")).await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_index_lists_templates_by_name_with_the_projects_labels(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let project = project_in(&organization).await?;
    let label = create!(Label::factory() { project: &project, name: "ops", color: "#000000" }).await?;
    let zebra = create!(TaskTemplate::factory() { project: &project, name: "Zebra" }).await?;
    let alpha = create!(TaskTemplate::factory() {
        project: &project,
        name: "Alpha",
        label_ids: Json(vec![label.id]),
        checklist: Json(vec!["One".to_owned()]),
    })
    .await?;
    TaskTemplate::factory().create().await?;

    app.get(format!("/projects/{}/templates", project.id))
        .acting_as(&guest)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Templates/Index")
        .equals("project.id", project.id)
        .has_count("templates", 2)
        .equals("templates.0.id", alpha.id)
        .equals("templates.0.label_ids", json!([label.id]))
        .equals("templates.0.checklist", json!(["One"]))
        .equals("templates.0.priority", "none")
        .equals("templates.1.id", zebra.id)
        .equals("labels", json!([{ "id": label.id, "name": "ops", "color": "#000000" }]));

    Ok(())
}

#[laravel::test]
async fn members_can_create_templates(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let label = create!(Label::factory() { project: &project }).await?;

    app.post(format!("/projects/{}/templates", project.id))
        .acting_as(&member)
        .inertia(json!({
            "name": "Release",
            "title": "Cut a release",
            "description": "Tag and publish",
            "priority": "high",
            "estimate_minutes": 60,
            "label_ids": [label.id, label.id],
            "checklist": ["Tag", "Publish"],
        }))
        .await
        .assert_redirect_to(format!("/projects/{}/templates", project.id));

    let template = TaskTemplate::first_where(TaskTemplate::project_id.eq(project.id))
        .await?
        .or_abort(404)?;

    assert_eq!(template.name, "Release");
    assert_eq!(template.title, "Cut a release");
    assert_eq!(template.description.as_deref(), Some("Tag and publish"));
    assert_eq!(template.priority, Priority::High);
    assert_eq!(template.estimate_minutes, Some(60));
    assert_eq!(template.label_ids, Json(vec![label.id]));
    assert_eq!(template.checklist, Json(vec!["Tag".to_owned(), "Publish".to_owned()]));

    Ok(())
}

#[laravel::test]
async fn missing_lists_and_priority_are_stored_empty(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;

    app.post(format!("/projects/{}/templates", project.id))
        .acting_as(&member)
        .inertia(json!({ "name": "Bare", "title": "Bare", "priority": null, "label_ids": null }))
        .await
        .assert_redirect();

    let template = TaskTemplate::first_where(TaskTemplate::project_id.eq(project.id))
        .await?
        .or_abort(404)?;

    assert_eq!(template.priority, Priority::None);
    assert_eq!(template.label_ids, Json(vec![]));
    assert_eq!(template.checklist, Json(Vec::<String>::new()));

    Ok(())
}

#[laravel::test]
async fn templates_are_validated(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let foreign = Label::factory().create().await?;
    create!(TaskTemplate::factory() { project: &project, name: "Taken" }).await?;
    let path = format!("/projects/{}/templates", project.id);
    let with = |field: &str, value: serde_json::Value| {
        let mut body = template("Fresh");
        body[field] = value;
        body
    };

    let invalid = [
        (with("name", json!("")), "name"),
        (with("name", json!("n".repeat(51))), "name"),
        (with("name", json!("Taken")), "name"),
        (with("title", json!("")), "title"),
        (with("title", json!("t".repeat(201))), "title"),
        (with("priority", json!("critical")), "priority"),
        (with("estimate_minutes", json!(100_001)), "estimate_minutes"),
        (with("label_ids", json!([foreign.id])), "label_ids"),
        (with("checklist", json!(["ok", ""])), "checklist.1"),
        (with("checklist", json!(["c".repeat(501)])), "checklist.0"),
        (with("checklist", json!(vec!["item"; 51])), "checklist"),
    ];

    for (body, field) in invalid {
        app.post(&path)
            .acting_as(&member)
            .from(&path)
            .inertia(body)
            .await
            .assert_redirect_back_with_errors(&[field]);
    }

    assert_eq!(project.task_templates().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn members_can_update_and_delete_templates(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let template = create!(TaskTemplate::factory() { project: &project, name: "Old" }).await?;
    create!(TaskTemplate::factory() { project: &project, name: "Other" }).await?;
    let index = format!("/projects/{}/templates", project.id);

    app.put(format!("/templates/{}", template.id))
        .acting_as(&member)
        .from(&index)
        .inertia(self::template("Other"))
        .await
        .assert_redirect_back_with_errors(&["name"]);
    app.put(format!("/templates/{}", template.id))
        .acting_as(&member)
        .inertia(json!({ "name": "Old", "title": "Renamed", "checklist": ["Only"] }))
        .await
        .assert_redirect_to(&index);

    let updated = TaskTemplate::find_or_fail(template.id).await?;

    assert_eq!(updated.title, "Renamed");
    assert_eq!(updated.priority, Priority::None);
    assert_eq!(updated.checklist, Json(vec!["Only".to_owned()]));

    app.delete(format!("/templates/{}", template.id))
        .acting_as(&member)
        .await
        .assert_redirect_to(&index);

    assert!(TaskTemplate::find(template.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn guests_archived_projects_and_outsiders_cannot_write_templates(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let admin = member_of(&organization, Role::Admin).await?;
    let project = project_in(&organization).await?;
    let archived = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let template = create!(TaskTemplate::factory() { project: &project }).await?;
    let archived_template = create!(TaskTemplate::factory() { project: &archived }).await?;

    app.post(format!("/projects/{}/templates", project.id))
        .acting_as(&guest)
        .inertia(self::template("New"))
        .await
        .assert_forbidden();
    app.delete(format!("/templates/{}", template.id))
        .acting_as(&guest)
        .await
        .assert_forbidden();
    app.post(format!("/templates/{}/tasks", template.id))
        .acting_as(&guest)
        .await
        .assert_forbidden();
    app.post(format!("/templates/{}/tasks", archived_template.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    let stranger = outsider().await?;

    app.get(format!("/projects/{}/templates", project.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.put(format!("/templates/{}", template.id))
        .acting_as(&stranger)
        .inertia(self::template("Mine"))
        .await
        .assert_not_found();
    app.post(format!("/templates/{}/tasks", template.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    assert_eq!(Task::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn templates_create_tasks_with_their_labels_and_checklist(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let kept = create!(Label::factory() { project: &project }).await?;
    let removed = create!(Label::factory() { project: &project }).await?;
    let template = create!(TaskTemplate::factory() {
        project: &project,
        name: "Release",
        title: "Cut a release",
        description: "Tag it",
        priority: Priority::Urgent,
        estimate_minutes: 45,
        label_ids: Json(vec![kept.id, removed.id]),
        checklist: Json(vec!["Tag".to_owned(), "Publish".to_owned()]),
    })
    .await?;
    removed.delete().await?;
    let events = event::fake();

    let response = app
        .post(format!("/templates/{}/tasks", template.id))
        .acting_as(&member)
        .inertia(json!({}))
        .await;

    let task = Task::query()
        .filter(Task::project_id.eq(project.id))
        .with(Task::labels)
        .first_or_fail()
        .await?;

    response
        .assert_redirect_to(format!("/tasks/{}", task.id))
        .assert_session_has("success", format!("Task {} created from Release.", task.key(&project)));
    assert_eq!(task.title, "Cut a release");
    assert_eq!(task.description.as_deref(), Some("Tag it"));
    assert_eq!(task.priority, Priority::Urgent);
    assert_eq!(task.estimate_minutes, Some(45));
    assert_eq!(task.column_id, columns[0].id);
    assert_eq!(task.reporter_id, Some(member.id));
    assert_eq!(
        task.labels.iter().map(|label| label.id).collect::<Vec<_>>(),
        vec![kept.id]
    );

    let items = task.checklist_items().order_by(ChecklistItem::position).get().await?;

    assert_eq!(
        items
            .iter()
            .map(|item| (item.body.as_str(), item.position, item.is_done))
            .collect::<Vec<_>>(),
        vec![("Tag", 0, false), ("Publish", 1, false)]
    );
    events.assert_dispatched_where::<TaskCreated>(|event| event.task_id == task.id);

    Ok(())
}

#[laravel::test]
async fn template_tasks_respect_the_first_columns_wip_limit(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let mut first: Column = columns[0].clone();
    update!(first { wip_limit: 0 }).await?;
    let template = create!(TaskTemplate::factory() {
        project: &project,
        checklist: Json(vec!["Never".to_owned()]),
    })
    .await?;
    let from = format!("/projects/{}/templates", project.id);

    app.post(format!("/templates/{}/tasks", template.id))
        .acting_as(&member)
        .from(&from)
        .await
        .assert_redirect_back_with_errors(&["column_id"]);

    assert_eq!(Task::query().count().await?, 0);
    assert_eq!(ChecklistItem::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn permissions_are_checked_before_the_input(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let project = project_in(&organization).await?;
    let template = create!(TaskTemplate::factory() { project: &project }).await?;

    app.post(format!("/projects/{}/templates", project.id))
        .acting_as(&guest)
        .inertia(json!({}))
        .await
        .assert_forbidden();
    app.put(format!("/templates/{}", template.id))
        .acting_as(&guest)
        .inertia(json!({}))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn label_errors_come_with_the_forms_other_errors(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let foreign = Label::factory().create().await?;
    let path = format!("/projects/{}/templates", project.id);

    app.post(&path)
        .acting_as(&member)
        .from(&path)
        .inertia(json!({ "name": "n".repeat(51), "title": "Ok", "label_ids": [foreign.id] }))
        .await
        .assert_redirect_back_with_errors(&["name", "label_ids"]);

    Ok(())
}
