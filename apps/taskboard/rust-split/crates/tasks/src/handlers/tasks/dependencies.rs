use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidatesRequest, invalid};
use taskboard_core::models::{Project, ProjectPolicy, Task, TaskDependency, User};
use taskboard_core::support::dependencies;
use taskboard_http::forms;

use crate::handlers::tasks;

#[laravel::input]
pub struct NewDependency {
    #[validate(bail, required)]
    blocked_by_id: i64,
}

impl ValidatesRequest for NewDependency {
    /// The project's task writers only, checked before the input is.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let (user, project) = forms::submitter_and_project(request).await?;

        user.authorize(ProjectPolicy::write_tasks, &project).await?;

        Ok(true)
    }

    /// The blocker must be a task of the same project.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let (_, project) = forms::submitter_and_project(request).await?;

        Ok(rules.field(
            "blocked_by_id",
            [Rule::exists(Task::id).filter(Task::project_id.eq(project.id))],
        ))
    }
}

/// Makes the task wait for another task of its project. The checks run in order and only the
/// first failure is reported.
pub async fn store(task: Task, Valid(input): Valid<NewDependency>) -> laravel::Result<Redirect> {
    let blocked_by_id = input.blocked_by_id;

    if blocked_by_id == task.id {
        invalid!(blocked_by_id => "A task cannot be blocked by itself.");
    }

    let exists = task
        .dependencies()
        .filter(TaskDependency::blocked_by_id.eq(blocked_by_id))
        .exists()
        .await?;

    if exists {
        invalid!(blocked_by_id => "This task is already blocked by that task.");
    }

    let edges = TaskDependency::edges_in(task.project_id).await?;

    if dependencies::would_create_cycle(&edges, task.id, blocked_by_id) {
        invalid!(blocked_by_id => "That task already waits on this one, so this would create a cycle.");
    }

    create!(TaskDependency {
        task: &task,
        blocked_by_id,
    })
    .await?;

    Ok(redirect!(tasks::show, &task).with("success", "Dependency added."))
}

/// Removes the dependency and returns to the blocked task, whichever side it was removed from.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    task_dependency: TaskDependency,
) -> laravel::Result<Redirect> {
    let task = Task::find_or_fail(task_dependency.task_id).await?;
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    task_dependency.delete().await?;

    Ok(redirect!(tasks::show, &task).with("success", "Dependency removed."))
}
