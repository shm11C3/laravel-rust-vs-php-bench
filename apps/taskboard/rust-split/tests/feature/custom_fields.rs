use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::models::{CustomField, CustomFieldKind, CustomFieldValue, Project, Role, Task};

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_in};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let field = CustomField::factory().create().await?;

    app.get(format!("/projects/{}/custom-fields", field.project_id))
        .await
        .assert_redirect_to("/login");
    app.post(format!("/projects/{}/custom-fields", field.project_id))
        .inertia(json!({ "name": "Size", "kind": "text" }))
        .await
        .assert_redirect_to("/login");
    app.put(format!("/custom-fields/{}", field.id))
        .inertia(json!({ "name": "Size" }))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/custom-fields/{}", field.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn viewers_see_the_fields_in_order(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let project = project_in(&organization).await?;
    create!(CustomField::factory() { project: &project, name: "Second", position: 1 }).await?;
    create!(CustomField::factory().select(&["S", "L"]) { project: &project, name: "First", position: 0 }).await?;

    app.get(format!("/projects/{}/custom-fields", project.id))
        .acting_as(&guest)
        .await
        .assert_ok()
        .assert_inertia()
        .component("CustomFields/Index")
        .equals("project.id", project.id)
        .has_count("fields", 2)
        .equals("fields.0.name", "First")
        .equals("fields.0.kind", "select")
        .equals("fields.0.options", json!(["S", "L"]))
        .equals("fields.0.required", false)
        .equals("fields.1.options", json!(null));

    app.get(format!("/projects/{}/custom-fields", project.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn managers_add_fields_at_the_end(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let project = project_in(&organization).await?;
    create!(CustomField::factory() { project: &project, position: 0 }).await?;

    app.post(format!("/projects/{}/custom-fields", project.id))
        .acting_as(&admin)
        .inertia(json!({ "name": "Size", "kind": "select", "options": ["Small", "Large"], "required": true }))
        .await
        .assert_redirect_to(format!("/projects/{}/custom-fields", project.id))
        .assert_session_has("success", "Custom field added.");

    let field = CustomField::first_where(CustomField::name.eq("Size")).await?.unwrap();

    assert_eq!(field.kind, CustomFieldKind::Select);
    assert_eq!(field.choices(), ["Small", "Large"]);
    assert!(field.required);
    assert_eq!(field.position, 1);

    Ok(())
}

#[laravel::test]
async fn options_are_ignored_for_other_kinds(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let project = project_in(&organization).await?;

    app.post(format!("/projects/{}/custom-fields", project.id))
        .acting_as(&admin)
        .inertia(json!({ "name": "Points", "kind": "number", "options": "anything" }))
        .await
        .assert_redirect_to(format!("/projects/{}/custom-fields", project.id));

    let field = CustomField::first_where(CustomField::name.eq("Points")).await?.unwrap();

    assert_eq!(field.options, None);
    assert!(!field.required);

    Ok(())
}

#[laravel::test]
async fn fields_need_a_unique_name_a_kind_and_good_options(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let project = project_in(&organization).await?;
    create!(CustomField::factory() { project: &project, name: "Size" }).await?;
    let url = format!("/projects/{}/custom-fields", project.id);

    app.post(&url)
        .acting_as(&admin)
        .from(&url)
        .inertia(json!({ "name": "", "kind": "colour", "required": null }))
        .await
        .assert_redirect_back_with_errors(&["name", "kind", "required"]);

    app.post(&url)
        .acting_as(&admin)
        .from(&url)
        .inertia(json!({ "name": "Size", "kind": "text" }))
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.post(&url)
        .acting_as(&admin)
        .from(&url)
        .inertia(json!({ "name": "Other", "kind": "select", "options": [] }))
        .await
        .assert_redirect_back_with_errors(&["options"]);

    app.post(&url)
        .acting_as(&admin)
        .from(&url)
        .inertia(json!({ "name": "Other", "kind": "select", "options": ["A", "A", "", "x".repeat(51)] }))
        .await
        .assert_redirect_back_with_errors(&["options.0", "options.1", "options.2", "options.3"]);

    assert_eq!(project.custom_fields().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn only_project_managers_on_active_projects_change_fields(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let admin = member_of(&organization, Role::Admin).await?;
    let project = project_in(&organization).await?;
    let archived = Project::factory().archived().recycle(&organization).create().await?;
    let field = create!(CustomField::factory() { project: &project }).await?;

    app.post(format!("/projects/{}/custom-fields", project.id))
        .acting_as(&member)
        .inertia(json!({ "name": "", "kind": "text" }))
        .await
        .assert_forbidden();
    app.put(format!("/custom-fields/{}", field.id))
        .acting_as(&member)
        .inertia(json!({ "name": "Renamed" }))
        .await
        .assert_forbidden();
    app.delete(format!("/custom-fields/{}", field.id))
        .acting_as(&member)
        .await
        .assert_forbidden();
    app.post(format!("/projects/{}/custom-fields", archived.id))
        .acting_as(&admin)
        .inertia(json!({ "name": "Size", "kind": "text" }))
        .await
        .assert_forbidden();
    app.delete(format!("/custom-fields/{}", field.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn updating_keeps_the_kind_and_drops_values_of_removed_options(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let project = project_in(&organization).await?;
    let field =
        create!(CustomField::factory().select(&["Small", "Medium", "Large"]).required() { project: &project }).await?;
    let small = Task::factory().recycle(&project).create().await?;
    let large = Task::factory().recycle(&project).create().await?;
    create!(CustomFieldValue {
        task: &small,
        custom_field: &field,
        value: "Small"
    })
    .await?;
    create!(CustomFieldValue {
        task: &large,
        custom_field: &field,
        value: "Large"
    })
    .await?;

    app.put(format!("/custom-fields/{}", field.id))
        .acting_as(&admin)
        .inertia(json!({ "name": "T-shirt size", "kind": "text", "options": ["Medium", "Large"] }))
        .await
        .assert_redirect_to(format!("/projects/{}/custom-fields", project.id))
        .assert_session_has("success", "Custom field updated.");

    let field = CustomField::find_or_fail(field.id).await?;

    assert_eq!(field.name, "T-shirt size");
    assert_eq!(field.kind, CustomFieldKind::Select);
    assert_eq!(field.choices(), ["Medium", "Large"]);
    assert!(field.required);
    assert_eq!(
        field.values().pluck(CustomFieldValue::value).await?,
        vec!["Large".to_owned()]
    );

    app.put(format!("/custom-fields/{}", field.id))
        .acting_as(&admin)
        .inertia(json!({ "name": "T-shirt size", "options": ["Large"], "required": false }))
        .await
        .assert_redirect();

    assert!(!CustomField::find_or_fail(field.id).await?.required);

    Ok(())
}

#[laravel::test]
async fn renaming_must_keep_names_unique(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let project = project_in(&organization).await?;
    let field = create!(CustomField::factory() { project: &project, name: "Size" }).await?;
    create!(CustomField::factory() { project: &project, name: "Points" }).await?;
    CustomField::factory().create().await?;

    app.put(format!("/custom-fields/{}", field.id))
        .acting_as(&admin)
        .from("/back")
        .inertia(json!({ "name": "Points" }))
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.put(format!("/custom-fields/{}", field.id))
        .acting_as(&admin)
        .inertia(json!({ "name": "Size" }))
        .await
        .assert_redirect_to(format!("/projects/{}/custom-fields", project.id));

    Ok(())
}

#[laravel::test]
async fn deleting_a_field_removes_its_values_and_closes_the_gap(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let project = project_in(&organization).await?;
    let first = create!(CustomField::factory() { project: &project, position: 0 }).await?;
    let second = create!(CustomField::factory() { project: &project, position: 1 }).await?;
    let task = Task::factory().recycle(&project).create().await?;
    create!(CustomFieldValue {
        task: &task,
        custom_field: &first,
        value: "x"
    })
    .await?;

    app.delete(format!("/custom-fields/{}", first.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/projects/{}/custom-fields", project.id))
        .assert_session_has("success", "Custom field deleted.");

    assert!(CustomField::find(first.id).await?.is_none());
    assert_eq!(CustomFieldValue::query().count().await?, 0);
    assert_eq!(CustomField::find_or_fail(second.id).await?.position, 0);

    Ok(())
}
