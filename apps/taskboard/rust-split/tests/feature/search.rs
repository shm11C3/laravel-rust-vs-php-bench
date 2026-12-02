use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use taskboard_core::models::{Comment, Organization, Project, Role, Task};

use crate::support::{member_named, organization_with, outsider, project_with_board};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;

    app.get(format!("/organizations/{}/search?q=bug", organization.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn outsiders_cannot_search_an_organization(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;

    app.get(format!("/organizations/{}/search?q=bug", organization.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn without_a_query_the_page_is_empty(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;

    app.get(format!("/organizations/{}/search", organization.id))
        .acting_as(&guest)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Search/Index")
        .equals("organization.id", organization.id)
        .equals("q", json!(null))
        .equals("tasks", json!([]))
        .equals("projects", json!([]))
        .equals("comments", json!([]));

    Ok(())
}

#[laravel::test]
async fn queries_must_be_two_to_a_hundred_characters(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    create!(Task::factory() { project: &project, column: &columns[0], position: 0, title: "a".repeat(101) }).await?;

    app.get(format!("/organizations/{}/search?q=+a+", organization.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .equals("q", "a")
        .equals("tasks", json!([]));
    app.get(format!(
        "/organizations/{}/search?q={}",
        organization.id,
        "a".repeat(101)
    ))
    .acting_as(&member)
    .await
    .assert_inertia()
    .equals("tasks", json!([]));
    app.get(format!("/organizations/{}/search?q=aa", organization.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .has_count("tasks", 1);

    Ok(())
}

#[laravel::test]
async fn tasks_match_by_title_description_or_key(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let older: Timestamp = "2026-12-01T00:00:00Z".parse()?;
    let newer: Timestamp = "2026-12-02T00:00:00Z".parse()?;
    let by_title = create!(Task::factory() {
        project: &project,
        column: &columns[0],
        position: 0,
        title: "Fix the LOGIN form",
        created_at: older,
    })
    .await?;
    let by_description = create!(Task::factory() {
        project: &project,
        column: &columns[0],
        position: 1,
        title: "Polish",
        description: "after login works",
        created_at: newer,
    })
    .await?;
    let by_key = create!(Task::factory() { project: &project, column: &columns[0], position: 2, number: 42 }).await?;
    create!(Task::factory() { project: &project, column: &columns[0], position: 3, title: "Unrelated" }).await?;

    app.get(format!("/organizations/{}/search?q=login", organization.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .equals("q", "login")
        .has_count("tasks", 2)
        .equals("tasks.0.id", by_description.id)
        .equals("tasks.1.id", by_title.id)
        .equals("tasks.1.key", by_title.key(&project))
        .equals(
            "tasks.0.project",
            json!({ "id": project.id, "key": project.key, "name": project.name }),
        )
        .has("tasks.0.labels")
        .has("tasks.0.milestone_id");

    app.get(format!(
        "/organizations/{}/search?q={}-42",
        organization.id,
        project.key.to_lowercase()
    ))
    .acting_as(&member)
    .await
    .assert_inertia()
    .has_count("tasks", 1)
    .equals("tasks.0.id", by_key.id);

    Ok(())
}

#[laravel::test]
async fn percent_signs_and_underscores_match_literally(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    create!(Task::factory() { project: &project, column: &columns[0], position: 0, title: "100% done" }).await?;
    create!(Task::factory() { project: &project, column: &columns[0], position: 1, title: "1000 done" }).await?;

    app.get(format!("/organizations/{}/search?q=0%25+d", organization.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .has_count("tasks", 1)
        .equals("tasks.0.title", "100% done");

    Ok(())
}

#[laravel::test]
async fn projects_match_by_name_or_key_and_include_archived_ones(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let website = create!(Project::factory() { organization: &organization, key: "WEB", name: "Website" }).await?;
    let archived =
        create!(Project::factory().archived() { organization: &organization, key: "OLD", name: "Old web" }).await?;
    create!(Project::factory().private() { organization: &organization, key: "SEC", name: "Secret web" }).await?;
    create!(Project::factory() { key: "WEBX", name: "Elsewhere" }).await?;

    app.get(format!("/organizations/{}/search?q=web", organization.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .has_count("projects", 2)
        .contains("projects", json!({ "id": website.id, "key": "WEB", "name": "Website" }))
        .contains(
            "projects",
            json!({ "id": archived.id, "key": "OLD", "name": "Old web" }),
        );

    Ok(())
}

#[laravel::test]
async fn comments_match_by_body_with_an_excerpt(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let ada = member_named(&organization, "Ada", Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task =
        create!(Task::factory() { project: &project, column: &columns[0], position: 0, title: "Deploy" }).await?;
    let body = format!("{}The DEPLOY failed again{}", "a".repeat(50), "b".repeat(50));
    let comment = create!(Comment {
        task: &task,
        author: &ada,
        body: &body
    })
    .await?;
    let hidden = Project::factory()
        .private()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let secret = create!(Task::factory() { project: &hidden, position: 0 }).await?;
    create!(Comment {
        task: &secret,
        author: &ada,
        body: "deploy secrets"
    })
    .await?;

    app.get(format!("/organizations/{}/search?q=deploy", organization.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .has_count("comments", 1)
        .equals("comments.0.id", comment.id)
        .equals(
            "comments.0.excerpt",
            format!("{}The DEPLOY failed again{}", "a".repeat(36), "b".repeat(27)),
        )
        .equals(
            "comments.0.task",
            json!({ "id": task.id, "key": task.key(&project), "title": "Deploy" }),
        )
        .equals("comments.0.user", json!({ "id": ada.id, "name": "Ada" }));

    Ok(())
}

#[laravel::test]
async fn results_are_limited_to_twenty_of_each_kind(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;

    for position in 0..21 {
        create!(Task::factory() { project: &project, column: &columns[0], position, title: "Same thing" }).await?;
    }

    app.get(format!("/organizations/{}/search?q=same", organization.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .has_count("tasks", 20);

    Ok(())
}
