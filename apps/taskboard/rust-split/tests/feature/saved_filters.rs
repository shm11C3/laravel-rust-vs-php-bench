use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::models::{Project, Role, SavedFilter};

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_in};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let filter = SavedFilter::factory().create().await?;

    app.get(format!("/projects/{}/saved-filters", filter.project_id))
        .await
        .assert_redirect_to("/login");
    app.post(format!("/projects/{}/saved-filters", filter.project_id))
        .inertia(json!({ "name": "Mine", "filters": {} }))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/saved-filters/{}", filter.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn people_see_only_their_own_filters(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let colleague = member_of(&organization, Role::Member).await?;
    let project = project_in(&organization).await?;
    let mine = create!(SavedFilter::factory() { user: &guest, project: &project, name: "Mine" }).await?;
    create!(SavedFilter::factory() { user: &colleague, project: &project, name: "Theirs" }).await?;

    app.get(format!("/projects/{}/saved-filters", project.id))
        .acting_as(&guest)
        .await
        .assert_ok()
        .assert_inertia()
        .component("SavedFilters/Index")
        .equals("project.id", project.id)
        .has_count("saved_filters", 1)
        .equals("saved_filters.0.id", mine.id)
        .equals("saved_filters.0.filters", json!({ "status": "open" }));

    Ok(())
}

#[laravel::test]
async fn filters_can_be_saved(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let project = project_in(&organization).await?;

    app.post(format!("/projects/{}/saved-filters", project.id))
        .acting_as(&guest)
        .inertia(json!({
            "name": "My urgent work",
            "filters": { "assignee": "me", "priority": "urgent", "q": null },
        }))
        .await
        .assert_redirect_to(format!("/projects/{}/saved-filters", project.id));

    let filter = SavedFilter::query().first_or_fail().await?;

    assert_eq!(filter.user_id, guest.id);
    assert_eq!(filter.project_id, project.id);
    assert_eq!(filter.name, "My urgent work");
    assert_eq!(filter.filters, json!({ "assignee": "me", "priority": "urgent" }));

    app.post(format!("/projects/{}/saved-filters", project.id))
        .acting_as(&guest)
        .inertia(json!({ "name": "Everything open", "filters": {} }))
        .await
        .assert_redirect();

    assert_eq!(SavedFilter::query().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn saved_filters_are_validated(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let url = format!("/projects/{}/saved-filters", project.id);
    create!(SavedFilter::factory() { user: &member, project: &project, name: "Taken" }).await?;

    for (body, field) in [
        (json!({ "name": "", "filters": {} }), "name"),
        (json!({ "name": "x".repeat(51), "filters": {} }), "name"),
        (json!({ "name": "Taken", "filters": {} }), "name"),
        (json!({ "name": "Odd", "filters": { "colour": "red" } }), "filters"),
        (json!({ "name": "Typed", "filters": { "label": 3 } }), "filters.label"),
        (
            json!({ "name": "Long", "filters": { "q": "x".repeat(201) } }),
            "filters.q",
        ),
        (json!({ "name": "Missing" }), "filters"),
    ] {
        app.post(&url)
            .acting_as(&member)
            .from(&url)
            .inertia(body)
            .await
            .assert_redirect_back_with_errors(&[field]);
    }

    assert_eq!(SavedFilter::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn names_only_need_to_be_unique_per_person(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let colleague = member_of(&organization, Role::Member).await?;
    let project = project_in(&organization).await?;
    create!(SavedFilter::factory() { user: &colleague, project: &project, name: "Shared name" }).await?;

    app.post(format!("/projects/{}/saved-filters", project.id))
        .acting_as(&member)
        .inertia(json!({ "name": "Shared name", "filters": {} }))
        .await
        .assert_redirect_to(format!("/projects/{}/saved-filters", project.id));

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
    let open = project_in(&organization).await?;

    app.get(format!("/projects/{}/saved-filters", private.id))
        .acting_as(&member)
        .await
        .assert_not_found();
    app.post(format!("/projects/{}/saved-filters", open.id))
        .acting_as(&outsider().await?)
        .inertia(json!({ "name": "Spy", "filters": {} }))
        .await
        .assert_not_found();

    assert_eq!(SavedFilter::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn people_can_delete_only_their_own_filters(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Admin).await?;
    let colleague = member_of(&organization, Role::Member).await?;
    let project = project_in(&organization).await?;
    let mine = create!(SavedFilter::factory() { user: &member, project: &project }).await?;
    let theirs = create!(SavedFilter::factory() { user: &colleague, project: &project }).await?;

    app.delete(format!("/saved-filters/{}", theirs.id))
        .acting_as(&member)
        .await
        .assert_not_found();
    app.delete(format!("/saved-filters/{}", mine.id))
        .acting_as(&member)
        .await
        .assert_redirect_to(format!("/projects/{}/saved-filters", project.id));

    app.assert_model_missing(&mine).await;
    app.assert_model_exists(&theirs).await;

    Ok(())
}
