pub mod tasks;

use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::Serialize;
use taskboard_core::models::{Column, LabelRef, Project, ProjectPolicy, User};
use taskboard_http::resources::Data;

const PER_PAGE: u64 = 25;

#[derive(Serialize)]
struct ColumnRow {
    id: i64,
    name: String,
    position: i32,
    wip_limit: Option<i32>,
    is_done: bool,
}

#[derive(Serialize)]
pub struct ProjectDetail {
    #[serde(flatten)]
    project: Project,
    columns: Vec<ColumnRow>,
    labels: Vec<LabelRef>,
}

/// The unarchived projects the token's owner can see, across all their organizations.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Paginator<Project>>> {
    let projects = Project::visible_anywhere_to(&user)
        .filter(Project::archived_at.is_null())
        .order_by(Project::id)
        .paginate(PER_PAGE)
        .await?
        .with_query_string();

    Ok(Json(projects))
}

/// The project with its columns in board order and its labels by name.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    project: Project,
) -> laravel::Result<Json<Data<ProjectDetail>>> {
    user.authorize(ProjectPolicy::view, &project).await?;

    let columns = project
        .columns()
        .order_by(Column::position)
        .order_by(Column::id)
        .get()
        .await?
        .into_iter()
        .map(|column| ColumnRow {
            id: column.id,
            name: column.name,
            position: column.position,
            wip_limit: column.wip_limit,
            is_done: column.is_done,
        })
        .collect();
    let labels = LabelRef::all_in(project.id).await?;

    Ok(Json(Data::new(ProjectDetail {
        project,
        columns,
        labels,
    })))
}
