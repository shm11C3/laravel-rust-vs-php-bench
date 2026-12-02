use std::collections::BTreeSet;

use laravel::model::{BelongsTo, BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Project, Task};

#[model]
pub struct Label {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub color: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub project: BelongsTo<Project>,
    #[belongs_to_many(table = "task_labels")]
    pub tasks: BelongsToMany<Task>,
}

impl Label {
    pub async fn is_name_taken(project_id: i64, name: &str, except: Option<i64>) -> laravel::Result<bool> {
        Label::query()
            .filter(Label::project_id.eq(project_id) & Label::name.eq(name))
            .filter(except.map(|id| Label::id.ne(id)))
            .exists()
            .await
    }

    /// Whether every ID names one of the project's labels.
    pub async fn all_belong_to(project_id: i64, ids: &[i64]) -> laravel::Result<bool> {
        let ids: Vec<i64> = ids.iter().copied().collect::<BTreeSet<_>>().into_iter().collect();

        if ids.is_empty() {
            return Ok(true);
        }

        let found = Label::query()
            .filter(Label::project_id.eq(project_id) & Label::id.is_in(&ids))
            .count()
            .await?;

        Ok(usize::try_from(found).is_ok_and(|found| found == ids.len()))
    }
}

/// The `{id, name, color}` shape pages use for a label.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LabelRef {
    pub id: i64,
    pub name: String,
    pub color: String,
}

impl LabelRef {
    /// The project's labels, by name.
    pub async fn all_in(project_id: i64) -> laravel::Result<Vec<LabelRef>> {
        let labels = Label::query()
            .filter(Label::project_id.eq(project_id))
            .order_by(Label::name)
            .order_by(Label::id)
            .get()
            .await?;

        Ok(labels.iter().map(LabelRef::from).collect())
    }
}

impl From<&Label> for LabelRef {
    fn from(label: &Label) -> Self {
        Self {
            id: label.id,
            name: label.name.clone(),
            color: label.color.clone(),
        }
    }
}

#[factory(Label)]
pub struct LabelFactory;

impl LabelFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Label> {
        create!(Label {
            project: Project::factory(),
            name: fake.unique().word(),
            color: "#3B82F6",
        })
    }
}
