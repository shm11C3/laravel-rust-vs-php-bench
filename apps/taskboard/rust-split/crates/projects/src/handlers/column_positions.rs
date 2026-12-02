use laravel::prelude::*;
use taskboard_core::models::{Column, Project, ProjectPolicy, User};
use taskboard_domain::actions;

use crate::handlers::projects;

#[laravel::input]
#[validate(authenticated)]
pub struct NewPosition {
    #[validate(required)]
    position: u32,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    column: Column,
    Valid(input): Valid<NewPosition>,
) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(column.project_id).await?;

    user.authorize(ProjectPolicy::update, &project).await?;

    actions::columns::move_to(&column, input.position as usize).await?;

    Ok(redirect!(projects::show, &project).with("success", "Column moved."))
}
