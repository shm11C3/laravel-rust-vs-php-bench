use laravel::model::{create, update};
use laravel::testing::prelude::*;
use taskboard_core::models::{Column, Project, Role, Task};

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_with_board};

async fn positions(project: &Project) -> laravel::Result<Vec<(String, i32)>> {
    let columns = project.columns().order_by(Column::position).get().await?;

    Ok(columns
        .into_iter()
        .map(|column| (column.name, column.position))
        .collect())
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let column = Column::factory().create().await?;

    app.post(format!("/projects/{}/columns", column.project_id))
        .inertia(json!({ "name": "Review" }))
        .await
        .assert_redirect_to("/login");
    app.put(format!("/columns/{}", column.id))
        .inertia(json!({ "name": "Review" }))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/columns/{}", column.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn managers_can_add_columns_at_the_end(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let (project, _) = project_with_board(&organization).await?;

    app.post(format!("/projects/{}/columns", project.id))
        .acting_as(&admin)
        .inertia(json!({ "name": "Review", "wip_limit": 3, "is_done": false }))
        .await
        .assert_redirect_to(format!("/projects/{}", project.id));

    app.assert_database_has(
        "columns",
        json!({ "project_id": project.id, "name": "Review", "position": 3, "wip_limit": 3, "is_done": false }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn column_input_is_validated(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let (project, columns) = project_with_board(&organization).await?;

    app.post(format!("/projects/{}/columns", project.id))
        .acting_as(&admin)
        .from(&format!("/projects/{}", project.id))
        .inertia(json!({ "name": "x".repeat(51), "wip_limit": 0 }))
        .await
        .assert_redirect_back_with_errors(&["name", "wip_limit"]);

    app.put(format!("/columns/{}", columns[0].id))
        .acting_as(&admin)
        .from(&format!("/projects/{}", project.id))
        .inertia(json!({ "name": "", "wip_limit": 1000 }))
        .await
        .assert_redirect_back_with_errors(&["name", "wip_limit"]);

    Ok(())
}

#[laravel::test]
async fn members_who_dont_lead_cannot_change_columns(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;

    app.post(format!("/projects/{}/columns", project.id))
        .acting_as(&member)
        .inertia(json!({ "name": "Review" }))
        .await
        .assert_forbidden();
    app.put(format!("/columns/{}", columns[0].id))
        .acting_as(&member)
        .inertia(json!({ "name": "Backlog" }))
        .await
        .assert_forbidden();
    app.delete(format!("/columns/{}", columns[0].id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    let outsider = outsider().await?;

    app.put(format!("/columns/{}", columns[0].id))
        .acting_as(&outsider)
        .inertia(json!({ "name": "Backlog" }))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn archived_projects_refuse_column_changes(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let project = Project::factory()
        .archived()
        .for_(Project::organization, &organization)
        .create()
        .await?;

    app.post(format!("/projects/{}/columns", project.id))
        .acting_as(&admin)
        .inertia(json!({ "name": "Review" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn managers_can_update_columns(app: Application) -> laravel::Result<()> {
    let (organization, lead) = organization_with(Role::Member).await?;
    let (mut project, columns) = project_with_board(&organization).await?;
    update!(project { lead: &lead }).await?;

    app.put(format!("/columns/{}", columns[1].id))
        .acting_as(&lead)
        .inertia(json!({ "name": "Doing", "wip_limit": 5, "is_done": false }))
        .await
        .assert_redirect_to(format!("/projects/{}", project.id));

    let column = Column::find_or_fail(columns[1].id).await?;

    assert_eq!(column.name, "Doing");
    assert_eq!(column.wip_limit, Some(5));

    Ok(())
}

#[laravel::test]
async fn fields_left_out_of_an_update_keep_their_values(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let (_, columns) = project_with_board(&organization).await?;

    app.put(format!("/columns/{}", columns[2].id))
        .acting_as(&admin)
        .inertia(json!({ "name": "Shipped" }))
        .await
        .assert_redirect();

    let column = Column::find_or_fail(columns[2].id).await?;

    assert_eq!(column.name, "Shipped");
    assert!(column.is_done);

    Ok(())
}

#[laravel::test]
async fn deleting_a_column_closes_the_gap(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let (project, columns) = project_with_board(&organization).await?;

    app.delete(format!("/columns/{}", columns[1].id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/projects/{}", project.id));

    assert_eq!(
        positions(&project).await?,
        [("To Do".to_owned(), 0), ("Done".to_owned(), 1)]
    );

    Ok(())
}

#[laravel::test]
async fn columns_with_tasks_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let (project, columns) = project_with_board(&organization).await?;
    create!(Task::factory() { project: &project, column: &columns[0] }).await?;

    app.delete(format!("/columns/{}", columns[0].id))
        .acting_as(&admin)
        .from(&format!("/projects/{}", project.id))
        .await
        .assert_redirect_back_with_errors(&["column"]);

    app.assert_model_exists(&columns[0]).await;

    Ok(())
}

#[laravel::test]
async fn guests_cannot_add_columns_even_to_projects_they_see(app: Application) -> laravel::Result<()> {
    let (organization, _) = organization_with(Role::Owner).await?;
    let guest = member_of(&organization, Role::Guest).await?;
    let (project, _) = project_with_board(&organization).await?;

    app.post(format!("/projects/{}/columns", project.id))
        .acting_as(&guest)
        .inertia(json!({ "name": "Review" }))
        .await
        .assert_forbidden();

    Ok(())
}
