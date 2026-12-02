use std::collections::BTreeMap;

use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Project, ProjectPolicy, SavedFilter, SavedFilterPolicy, User};

/// `filters` uses the task list's query keys. An empty object stands for the default list.
#[laravel::input]
#[validate(authorize(ProjectPolicy::view, route("project")))]
pub struct NewSavedFilter {
    #[validate(required, max_length(50))]
    name: String,
    #[validate(
        present,
        allowed_keys("assignee", "label", "priority", "due", "q", "status"),
        each(max_length(200))
    )]
    filters: BTreeMap<String, Option<String>>,
}

pub async fn index(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::view, &project).await?;

    let saved_filters = SavedFilter::query()
        .filter(SavedFilter::user_id.eq(user.id) & SavedFilter::project_id.eq(project.id))
        .order_by(SavedFilter::name)
        .get()
        .await?;

    Ok(inertia::render("SavedFilters/Index", props! { project, saved_filters }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    project: Project,
    Valid(input): Valid<NewSavedFilter>,
) -> laravel::Result<Redirect> {
    let taken = SavedFilter::query()
        .filter(SavedFilter::user_id.eq(user.id) & SavedFilter::project_id.eq(project.id))
        .filter(SavedFilter::name.eq(&input.name))
        .exists()
        .await?;

    if taken {
        invalid!(name => "You already have a saved filter with this name.");
    }

    let filters: BTreeMap<String, String> = input
        .filters
        .into_iter()
        .filter_map(|(key, value)| Some((key, value?)))
        .collect();

    create!(SavedFilter {
        user: &user,
        project: &project,
        name: input.name,
        filters: serde_json::to_value(filters)?,
    })
    .await?;

    Ok(redirect!(index, &project).with("success", "Filter saved."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, saved_filter: SavedFilter) -> laravel::Result<Redirect> {
    user.authorize(SavedFilterPolicy::delete, &saved_filter).await?;

    let project_id = saved_filter.project_id;

    saved_filter.delete().await?;

    Ok(redirect!(index, project_id).with("success", "Saved filter deleted."))
}
