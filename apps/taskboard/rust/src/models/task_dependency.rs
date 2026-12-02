use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Task;

/// The task can't be completed until the task it's blocked by is.
#[model]
pub struct TaskDependency {
    pub id: i64,
    pub task_id: i64,
    pub blocked_by_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub task: BelongsTo<Task>,
    #[belongs_to(foreign_key = "blocked_by_id")]
    pub blocker: BelongsTo<Task>,
}

impl TaskDependency {
    /// Every `(task, blocked by)` edge between the project's tasks.
    pub async fn edges_in(project_id: i64) -> laravel::Result<Vec<(i64, i64)>> {
        let tasks = Task::query()
            .filter(Task::project_id.eq(project_id))
            .select_column(Task::id);
        let dependencies = TaskDependency::query()
            .filter(TaskDependency::task_id.is_in(tasks))
            .get()
            .await?;

        Ok(dependencies
            .iter()
            .map(|dependency| (dependency.task_id, dependency.blocked_by_id))
            .collect())
    }
}

#[factory(TaskDependency)]
pub struct TaskDependencyFactory;

impl TaskDependencyFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<TaskDependency> {
        create!(TaskDependency {
            task: Task::factory(),
            blocker: Task::factory(),
        })
    }
}
