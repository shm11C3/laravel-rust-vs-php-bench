use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Task, User};

#[model]
pub struct Watcher {
    pub id: i64,
    pub task_id: i64,
    pub user_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub task: BelongsTo<Task>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Watcher)]
pub struct WatcherFactory;

impl WatcherFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Watcher> {
        create!(Watcher {
            task: Task::factory(),
            user: User::factory(),
        })
    }
}
