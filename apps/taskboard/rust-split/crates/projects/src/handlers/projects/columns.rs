use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Sometimes, invalid};
use taskboard_core::models::{Column, Project, ProjectPolicy, User};
use taskboard_domain::actions;

use crate::handlers::projects;

#[laravel::input(fills = Column)]
#[validate(authorize(ProjectPolicy::update, route("project")))]
pub struct NewColumn {
    #[validate(required, max_length(50))]
    name: String,
    #[validate(min_value(1), max_value(999))]
    wip_limit: Option<i32>,
    #[serde(default)]
    is_done: bool,
}

#[laravel::input(fills = Column)]
#[validate(authenticated)]
pub struct ColumnChanges {
    #[validate(required, max_length(50))]
    name: Sometimes<String>,
    #[validate(min_value(1), max_value(999))]
    wip_limit: Sometimes<Option<i32>>,
    is_done: Sometimes<bool>,
}

pub async fn store(project: Project, Valid(input): Valid<NewColumn>) -> laravel::Result<Redirect> {
    let position = actions::columns::next_position(project.id).await?;

    create!(Column {
        project: &project,
        position,
        ..input
    })
    .await?;

    Ok(redirect!(projects::show, &project).with("success", "Column added."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut column: Column,
    Valid(input): Valid<ColumnChanges>,
) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(column.project_id).await?;

    user.authorize(ProjectPolicy::update, &project).await?;

    update!(column { ..input }).await?;

    Ok(redirect!(projects::show, &project).with("success", "Column updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, column: Column) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(column.project_id).await?;

    user.authorize(ProjectPolicy::update, &project).await?;

    if column.tasks().exists().await? {
        invalid!(column => "Move or delete this column's tasks before deleting it.");
    }

    actions::columns::delete(column).await?;

    Ok(redirect!(projects::show, &project).with("success", "Column deleted."))
}
