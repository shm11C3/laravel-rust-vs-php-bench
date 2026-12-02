use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Priority, Project};

/// A blueprint for tasks a project creates again and again, with labels and a checklist.
#[model]
pub struct TaskTemplate {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub title: String,
    pub description: Option<String>,
    #[default]
    pub priority: Priority,
    pub estimate_minutes: Option<i32>,
    #[default]
    pub label_ids: Json<Vec<i64>>,
    #[default]
    pub checklist: Json<Vec<String>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub project: BelongsTo<Project>,
}

#[factory(TaskTemplate)]
pub struct TaskTemplateFactory;

impl TaskTemplateFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TaskTemplate> {
        create!(TaskTemplate {
            project: Project::factory(),
            name: fake.unique().word(),
            title: fake.sentence(),
        })
    }
}
