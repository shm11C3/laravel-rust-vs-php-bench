use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Task;

#[model]
pub struct ChecklistItem {
    pub id: i64,
    pub task_id: i64,
    pub body: String,
    #[default]
    pub is_done: bool,
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub task: BelongsTo<Task>,
}

#[factory(ChecklistItem)]
pub struct ChecklistItemFactory;

impl ChecklistItemFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ChecklistItem> {
        create!(ChecklistItem {
            task: Task::factory(),
            body: fake.sentence(),
            position: 0,
        })
    }
}
