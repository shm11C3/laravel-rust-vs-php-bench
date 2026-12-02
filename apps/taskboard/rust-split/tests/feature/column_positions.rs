use laravel::testing::prelude::*;
use taskboard_core::models::{Column, Project, Role};

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_with_board};

async fn names_in_order(project: &Project) -> laravel::Result<Vec<(String, i32)>> {
    let columns = project.columns().order_by(Column::position).get().await?;

    Ok(columns
        .into_iter()
        .map(|column| (column.name, column.position))
        .collect())
}

fn order(names: [&str; 3]) -> Vec<(String, i32)> {
    (0..)
        .zip(names)
        .map(|(position, name)| (name.to_owned(), position))
        .collect()
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let column = Column::factory().create().await?;

    app.put(format!("/columns/{}/position", column.id))
        .inertia(json!({ "position": 0 }))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn managers_can_move_columns(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let (project, columns) = project_with_board(&organization).await?;

    app.put(format!("/columns/{}/position", columns[2].id))
        .acting_as(&admin)
        .inertia(json!({ "position": 0 }))
        .await
        .assert_redirect_to(format!("/projects/{}", project.id));

    assert_eq!(names_in_order(&project).await?, order(["Done", "To Do", "In Progress"]));

    Ok(())
}

#[laravel::test]
async fn positions_past_the_end_move_the_column_last(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let (project, columns) = project_with_board(&organization).await?;

    app.put(format!("/columns/{}/position", columns[0].id))
        .acting_as(&admin)
        .inertia(json!({ "position": 99 }))
        .await
        .assert_redirect();

    assert_eq!(names_in_order(&project).await?, order(["In Progress", "Done", "To Do"]));

    Ok(())
}

#[laravel::test]
async fn positions_must_be_whole_numbers_from_zero(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let (project, columns) = project_with_board(&organization).await?;

    for position in [json!(-1), json!(null), json!("first")] {
        app.put(format!("/columns/{}/position", columns[0].id))
            .acting_as(&admin)
            .from(&format!("/projects/{}", project.id))
            .inertia(json!({ "position": position }))
            .await
            .assert_redirect_back_with_errors(&["position"]);
    }

    Ok(())
}

#[laravel::test]
async fn only_managers_can_move_columns(app: Application) -> laravel::Result<()> {
    let (organization, _) = organization_with(Role::Owner).await?;
    let member = member_of(&organization, Role::Member).await?;
    let (_, columns) = project_with_board(&organization).await?;

    app.put(format!("/columns/{}/position", columns[0].id))
        .acting_as(&member)
        .inertia(json!({ "position": 2 }))
        .await
        .assert_forbidden();

    app.put(format!("/columns/{}/position", columns[0].id))
        .acting_as(&outsider().await?)
        .inertia(json!({ "position": 2 }))
        .await
        .assert_not_found();

    Ok(())
}
