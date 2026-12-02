use app::models::{Label, Project, Role, Task, TaskLabel};
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_in};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let label = Label::factory().create().await?;

    app.get(format!("/projects/{}/labels", label.project_id))
        .await
        .assert_redirect_to("/login");
    app.post(format!("/projects/{}/labels", label.project_id))
        .inertia(json!({ "name": "Bug", "color": "#FF0000" }))
        .await
        .assert_redirect_to("/login");
    app.put(format!("/labels/{}", label.id))
        .inertia(json!({ "name": "Bug", "color": "#FF0000" }))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/labels/{}", label.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn viewers_see_labels_with_task_counts(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let project = project_in(&organization).await?;
    let label = create!(Label::factory() { project: &project, name: "Bug" }).await?;
    let task = Task::factory().recycle(&project).create().await?;
    TaskLabel::attach(task.id, &[label.id]).await?;

    app.get(format!("/projects/{}/labels", project.id))
        .acting_as(&guest)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Labels/Index")
        .equals("project.id", project.id)
        .has_count("labels", 1)
        .equals("labels.0.name", "Bug")
        .equals("labels.0.tasks_count", 1);

    app.get(format!("/projects/{}/labels", project.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn members_can_create_labels(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;

    app.post(format!("/projects/{}/labels", project.id))
        .acting_as(&member)
        .inertia(json!({ "name": "Bug", "color": "#ff0000" }))
        .await
        .assert_redirect_to(format!("/projects/{}/labels", project.id));

    app.assert_database_has(
        "labels",
        json!({ "project_id": project.id, "name": "Bug", "color": "#ff0000" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn label_input_is_validated(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    create!(Label::factory() { project: &project, name: "Bug" }).await?;

    app.post(format!("/projects/{}/labels", project.id))
        .acting_as(&member)
        .from(&format!("/projects/{}/labels", project.id))
        .inertia(json!({ "name": "x".repeat(31), "color": "red" }))
        .await
        .assert_redirect_back_with_errors(&["name", "color"]);

    app.post(format!("/projects/{}/labels", project.id))
        .acting_as(&member)
        .from(&format!("/projects/{}/labels", project.id))
        .inertia(json!({ "name": "Bug", "color": "#00FF00" }))
        .await
        .assert_redirect_back_with_errors(&["name"]);

    Ok(())
}

#[laravel::test]
async fn names_only_need_to_be_unique_within_a_project(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    create!(Label::factory() { name: "Bug" }).await?;

    app.post(format!("/projects/{}/labels", project.id))
        .acting_as(&member)
        .inertia(json!({ "name": "Bug", "color": "#00FF00" }))
        .await
        .assert_redirect()
        .assert_valid(&[]);

    Ok(())
}

#[laravel::test]
async fn guests_and_archived_projects_cannot_take_new_labels(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let admin = member_of(&organization, Role::Admin).await?;
    let project = project_in(&organization).await?;
    let archived = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;

    app.post(format!("/projects/{}/labels", project.id))
        .acting_as(&guest)
        .inertia(json!({ "name": "Bug", "color": "#FF0000" }))
        .await
        .assert_forbidden();

    app.post(format!("/projects/{}/labels", archived.id))
        .acting_as(&admin)
        .inertia(json!({ "name": "Bug", "color": "#FF0000" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn members_can_update_labels(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let label = create!(Label::factory() { project: &project, name: "Bug" }).await?;

    app.put(format!("/labels/{}", label.id))
        .acting_as(&member)
        .inertia(json!({ "name": "Bug", "color": "#123ABC" }))
        .await
        .assert_redirect_to(format!("/projects/{}/labels", project.id));

    assert_eq!(Label::find_or_fail(label.id).await?.color, "#123ABC");

    Ok(())
}

#[laravel::test]
async fn updates_cannot_take_another_labels_name(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    create!(Label::factory() { project: &project, name: "Bug" }).await?;
    let label = create!(Label::factory() { project: &project, name: "Feature" }).await?;

    app.put(format!("/labels/{}", label.id))
        .acting_as(&member)
        .from(&format!("/projects/{}/labels", project.id))
        .inertia(json!({ "name": "Bug", "color": "#123ABC" }))
        .await
        .assert_redirect_back_with_errors(&["name"]);

    Ok(())
}

#[laravel::test]
async fn labels_of_hidden_projects_cannot_be_changed(app: Application) -> laravel::Result<()> {
    let label = Label::factory().create().await?;
    let (organization, guest) = organization_with(Role::Guest).await?;
    let own = create!(Label::factory() { project: &project_in(&organization).await? }).await?;
    let outsider = outsider().await?;

    app.put(format!("/labels/{}", label.id))
        .acting_as(&outsider)
        .inertia(json!({ "name": "Mine", "color": "#123ABC" }))
        .await
        .assert_not_found();
    app.delete(format!("/labels/{}", label.id))
        .acting_as(&outsider)
        .await
        .assert_not_found();
    app.delete(format!("/labels/{}", own.id))
        .acting_as(&guest)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn members_can_delete_labels(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let label = create!(Label::factory() { project: &project }).await?;

    app.delete(format!("/labels/{}", label.id))
        .acting_as(&member)
        .await
        .assert_redirect_to(format!("/projects/{}/labels", project.id));

    app.assert_model_missing(&label).await;

    Ok(())
}
