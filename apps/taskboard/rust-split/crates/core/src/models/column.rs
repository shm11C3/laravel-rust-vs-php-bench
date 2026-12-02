use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Project, Task};
use crate::support::wip;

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

impl Column {
    /// The project's leftmost column that is, or isn't, a done column.
    pub async fn first_of(project_id: i64, is_done: bool) -> laravel::Result<Option<Column>> {
        Column::query()
            .filter(Column::project_id.eq(project_id) & Column::is_done.eq(is_done))
            .order_by(Column::position)
            .order_by(Column::id)
            .first()
            .await
    }

    /// Whether the column's WIP limit leaves room for one more unfinished task.
    pub async fn has_room(&self) -> laravel::Result<bool> {
        if self.wip_limit.is_none() {
            return Ok(true);
        }

        let open_tasks = self.tasks().filter(Task::completed_at.is_null()).count().await?;

        Ok(wip::admits(self.wip_limit, open_tasks))
    }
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
