use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::events::TaskUpdated;
use taskboard_core::models::{
    Ability, CustomField, CustomFieldKind, CustomFieldValue, Project, Role, SavedFilter, Task,
};

use crate::support::{BearerToken, InertiaVisit, member_of, organization_with, outsider, project_in, token_for};

async fn value_of(task: &Task, field: &CustomField) -> laravel::Result<Option<String>> {
    CustomFieldValue::query()
        .filter(CustomFieldValue::task_id.eq(task.id) & CustomFieldValue::custom_field_id.eq(field.id))
        .value(CustomFieldValue::value)
        .await
}

async fn set_value(task: &Task, field: &CustomField, value: &str) -> laravel::Result<()> {
    create!(CustomFieldValue {
        task,
        custom_field: field,
        value
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.put(format!("/tasks/{}/custom-fields", task.id))
        .inertia(json!({ "values": {} }))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn members_set_and_clear_values(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let points =
        create!(CustomField::factory().kind(CustomFieldKind::Number) { project: &project, name: "Points" }).await?;
    let notes = create!(CustomField::factory() { project: &project, name: "Notes" }).await?;
    let task = Task::factory().recycle(&project).create().await?;
    set_value(&task, &notes, "Old").await?;
    let events = event::fake();

    app.put(format!("/tasks/{}/custom-fields", task.id))
        .acting_as(&member)
        .inertia(json!({ "values": { points.id.to_string(): 2.0, notes.id.to_string(): "" } }))
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id))
        .assert_session_has("success", "Custom fields updated.");

    assert_eq!(value_of(&task, &points).await?.as_deref(), Some("2"));
    assert_eq!(value_of(&task, &notes).await?, None);
    events.assert_dispatched_where::<TaskUpdated>(|event| {
        event.task_id == task.id
            && serde_json::to_value(&event.changes).ok()
                == Some(json!({ "custom_fields": { "Points": [null, "2"], "Notes": ["Old", null] } }))
    });

    Ok(())
}

#[laravel::test]
async fn unchanged_values_announce_nothing(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let field = create!(CustomField::factory() { project: &project }).await?;
    let other = create!(CustomField::factory().required() { project: &project }).await?;
    let task = Task::factory().recycle(&project).create().await?;
    set_value(&task, &field, "Same").await?;
    let events = event::fake();

    app.put(format!("/tasks/{}/custom-fields", task.id))
        .acting_as(&member)
        .inertia(json!({ "values": { field.id.to_string(): "Same" } }))
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    events.assert_not_dispatched::<TaskUpdated>();
    assert_eq!(value_of(&task, &other).await?, None);

    Ok(())
}

#[laravel::test]
async fn values_must_fit_their_fields(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let date = create!(CustomField::factory().kind(CustomFieldKind::Date) { project: &project }).await?;
    let size = create!(CustomField::factory().select(&["S", "L"]).required() { project: &project }).await?;
    let fine = create!(CustomField::factory() { project: &project }).await?;
    let elsewhere = CustomField::factory().create().await?;
    let task = Task::factory().recycle(&project).create().await?;

    app.put(format!("/tasks/{}/custom-fields", task.id))
        .acting_as(&member)
        .from(&format!("/tasks/{}", task.id))
        .inertia(json!({ "values": {
            date.id.to_string(): "2026-02-30",
            size.id.to_string(): null,
            fine.id.to_string(): "Kept back",
            elsewhere.id.to_string(): "x",
            "abc": "x",
        } }))
        .await
        .assert_redirect_back_with_errors(&[
            &format!("values.{}", date.id),
            &format!("values.{}", size.id),
            &format!("values.{}", elsewhere.id),
            "values.abc",
        ]);

    assert_eq!(value_of(&task, &fine).await?, None);

    app.put(format!("/tasks/{}/custom-fields", task.id))
        .acting_as(&member)
        .from(&format!("/tasks/{}", task.id))
        .inertia(json!({ "values": "nope" }))
        .await
        .assert_redirect_back_with_errors(&["values"]);

    Ok(())
}

#[laravel::test]
async fn guests_archived_projects_and_outsiders_cannot_set_values(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let project = project_in(&organization).await?;
    let task = Task::factory().recycle(&project).create().await?;
    let archived = Project::factory().archived().recycle(&organization).create().await?;
    let archived_task = Task::factory().recycle(&archived).create().await?;
    let admin = member_of(&organization, Role::Admin).await?;

    app.put(format!("/tasks/{}/custom-fields", task.id))
        .acting_as(&guest)
        .inertia(json!({ "values": "invalid" }))
        .await
        .assert_forbidden();
    app.put(format!("/tasks/{}/custom-fields", archived_task.id))
        .acting_as(&admin)
        .inertia(json!({ "values": {} }))
        .await
        .assert_forbidden();
    app.put(format!("/tasks/{}/custom-fields", task.id))
        .acting_as(&outsider().await?)
        .inertia(json!({ "values": {} }))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_task_page_and_api_show_every_field_with_its_value(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let project = project_in(&organization).await?;
    let size =
        create!(CustomField::factory().select(&["S", "L"]).required() { project: &project, name: "Size", position: 0 })
            .await?;
    let notes = create!(CustomField::factory() { project: &project, name: "Notes", position: 1 }).await?;
    let task = Task::factory().recycle(&project).create().await?;
    set_value(&task, &size, "L").await?;
    let expected = json!([
        { "id": size.id, "name": "Size", "kind": "select", "options": ["S", "L"], "required": true, "value": "L" },
        { "id": notes.id, "name": "Notes", "kind": "text", "options": null, "required": false, "value": null },
    ]);

    app.get(format!("/tasks/{}", task.id))
        .acting_as(&guest)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("custom_fields", expected.clone())
        .equals("task.custom_fields", expected.clone());

    app.get(format!("/api/v1/tasks/{}", task.id))
        .bearer(&token_for(&guest, &[Ability::Read]).await?)
        .await
        .assert_ok()
        .assert_json_path("data.custom_fields", expected);

    Ok(())
}

#[laravel::test]
async fn the_task_list_filters_by_custom_field_values(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let size =
        create!(CustomField::factory().select(&["S", "L"]) { project: &project, name: "Size", position: 0 }).await?;
    let notes = create!(CustomField::factory() { project: &project, name: "Notes", position: 1 }).await?;
    let large = Task::factory().recycle(&project).create().await?;
    let small = Task::factory().recycle(&project).create().await?;
    set_value(&large, &size, "L").await?;
    set_value(&large, &notes, "Done soon").await?;
    set_value(&small, &size, "S").await?;

    app.get(format!(
        "/projects/{}/tasks?cf[{}]=L&cf[{}]=Done%20soon&cf[abc]=x&cf[99]=",
        project.id, size.id, notes.id
    ))
    .acting_as(&member)
    .await
    .assert_ok()
    .assert_inertia()
    .has_count("tasks.data", 1)
    .equals("tasks.data.0.id", large.id)
    .equals(
        "filters",
        json!({ format!("cf.{}", size.id): "L", format!("cf.{}", notes.id): "Done soon" }),
    )
    .equals(
        "custom_fields",
        json!([
            { "id": size.id, "name": "Size", "kind": "select", "options": ["S", "L"] },
            { "id": notes.id, "name": "Notes", "kind": "text", "options": null },
        ]),
    );

    app.get(format!("/projects/{}/tasks?cf[{}]=l", project.id, size.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .has_count("tasks.data", 0);

    app.get(format!("/api/v1/projects/{}/tasks?cf[{}]=S", project.id, size.id))
        .bearer(&token_for(&member, &[Ability::Read]).await?)
        .await
        .assert_ok()
        .assert_json_path("total", 1)
        .assert_json_path("data.0.id", small.id);

    Ok(())
}

#[laravel::test]
async fn saved_filters_may_keep_custom_field_keys(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let url = format!("/projects/{}/saved-filters", project.id);

    app.post(&url)
        .acting_as(&member)
        .inertia(json!({ "name": "Large", "filters": { "cf.12": "L", "status": "all" } }))
        .await
        .assert_redirect_to(&url);

    let saved = SavedFilter::first_where(SavedFilter::name.eq("Large")).await?.unwrap();

    assert_eq!(saved.filters, json!({ "cf.12": "L", "status": "all" }));

    app.post(&url)
        .acting_as(&member)
        .from(&url)
        .inertia(json!({ "name": "Bad", "filters": { "cf.x": "L" } }))
        .await
        .assert_redirect_back_with_errors(&["filters"]);

    app.post(&url)
        .acting_as(&member)
        .from(&url)
        .inertia(json!({ "name": "Long", "filters": { "cf.3": "x".repeat(201) } }))
        .await
        .assert_redirect_back_with_errors(&["filters.cf.3"]);

    Ok(())
}
