use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Project, Task};

#[model]
pub struct Column {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub position: i32,
    pub wip_limit: Option<i32>,
    #[default]
    pub is_done: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub project: BelongsTo<Project>,
    #[has_many]
    pub tasks: HasMany<Task>,
}

#[factory(Column)]
pub struct ColumnFactory;

impl ColumnFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Column> {
        create!(Column {
            project: Project::factory(),
            name: fake.word(),
            position: 0,
        })
    }

    #[must_use]
    pub fn done(self) -> Self {
        self.state(|column, _| column.is_done(true))
    }

    #[must_use]
    pub fn at(self, position: i32) -> Self {
        self.state(move |column, _| column.position(position))
    }
}
