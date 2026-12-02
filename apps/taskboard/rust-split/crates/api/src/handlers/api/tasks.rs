pub mod comments;
pub mod time_entries;

use laravel::http::NoContent;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{Rules, Sometimes, ValidatesRequest};
use taskboard_core::models::{Priority, Project, ProjectPolicy, Recurrence, Task, User};
use taskboard_domain::actions;
use taskboard_http::forms;
use taskboard_http::resources::{Data, TaskDetail};

/// The web edit form's fields, each optional: only the fields sent change. A `null` priority or
/// recurrence means none, as in the web form.
#[laravel::input(fills = Task)]
pub struct TaskPatch {
    #[validate(required, max_length(200))]
    title: Sometimes<String>,
    #[validate(max_length(20000))]
    description: Sometimes<Option<String>>,
    #[fill(skip)]
    priority: Sometimes<Option<Priority>>,
    due_on: Sometimes<Option<Date>>,
    #[validate(min_value(1), max_value(100_000))]
    estimate_minutes: Sometimes<Option<i32>>,
    #[fill(skip)]
    recurrence: Sometimes<Option<Recurrence>>,
    milestone_id: Sometimes<Option<i64>>,
}

impl ValidatesRequest for TaskPatch {
    /// The task's writers only, checked before the input is.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let (user, project) = forms::submitter_and_project(request).await?;

        user.authorize(ProjectPolicy::write_tasks, &project).await?;

        Ok(true)
    }

    /// A milestone must be one of the task's project.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let (_, project) = forms::submitter_and_project(request).await?;

        Ok(rules.field("milestone_id", [forms::milestone_of(&project)]))
    }
}

/// The task as the task page shows it.
pub async fn show(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Json<Data<TaskDetail>>> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::view, &project).await?;

    Ok(Json(Data::new(TaskDetail::load(&project, task.id).await?)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut task: Task,
    Valid(input): Valid<TaskPatch>,
) -> laravel::Result<Json<Data<TaskDetail>>> {
    let project = Project::find_or_fail(task.project_id).await?;

    let before = task.clone();
    let priority = match input.priority {
        Sometimes::Present(priority) => priority.unwrap_or_default(),
        Sometimes::Missing => task.priority,
    };
    let recurrence = match input.recurrence {
        Sometimes::Present(recurrence) => recurrence.unwrap_or_default(),
        Sometimes::Missing => task.recurrence,
    };

    update!(task {
        priority,
        recurrence,
        ..input
    })
    .await?;

    actions::tasks::updated(&before, &task, &user).await?;

    Ok(Json(Data::new(TaskDetail::load(&project, task.id).await?)))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<NoContent> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    actions::tasks::delete(task).await?;

    Ok(NoContent)
}
