use laravel::http::Created;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use taskboard_core::models::{Project, ProjectPolicy, Task, User};
use taskboard_domain::actions;
use taskboard_http::resources::{Data, TaskSummary};
use taskboard_tasks::handlers::projects::tasks::{self, NewTask, TaskFilters};

/// The web task list as JSON: the same filters and order, 25 a page.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    project: Project,
    Query(filters): Query<TaskFilters>,
) -> laravel::Result<Json<Paginator<TaskSummary>>> {
    user.authorize(ProjectPolicy::view, &project).await?;

    Ok(Json(tasks::page(&project, &user, &filters).await?))
}

/// Creates a task with the web form's input and rules.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    project: Project,
    Valid(input): Valid<NewTask>,
) -> laravel::Result<Created<Data<TaskSummary>>> {
    let (column_id, draft) = input.into_parts();
    let task = actions::tasks::add(&project, column_id, &user, draft).await?;
    let summary = TaskSummary::load(&project, Task::query().filter(Task::id.eq(task.id)))
        .await?
        .pop()
        .or_abort(404)?;

    Ok(Created(Data::new(summary)))
}
