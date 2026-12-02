use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use taskboard_core::models::{Activity, Project, ProjectPolicy, User};
use taskboard_http::resources::ActivityEntry;

const PER_PAGE: u64 = 30;

/// The project's activity log, newest first.
pub async fn index(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::view, &project).await?;

    let activities = Activity::query()
        .filter(Activity::project_id.eq(project.id))
        .with((Activity::user, Activity::task))
        .order_by(Activity::created_at.desc())
        .order_by(Activity::id.desc())
        .paginate(PER_PAGE)
        .await?
        .with_query_string()
        .map(|activity| ActivityEntry::new(&activity, &project));

    Ok(inertia::render("Activities/Index", props! { project, activities }))
}
