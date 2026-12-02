use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{Task, User};

#[model]
pub struct TimeEntry {
    pub id: i64,
    pub task_id: i64,
    pub user_id: i64,
    pub spent_on: Date,
    pub minutes: i32,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub task: BelongsTo<Task>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(TimeEntry)]
pub struct TimeEntryFactory;

impl TimeEntryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TimeEntry> {
        create!(TimeEntry {
            task: Task::factory(),
            user: User::factory(),
            spent_on: fake.past_date(30.days()),
            minutes: fake.number(15..=480),
        })
    }
}
