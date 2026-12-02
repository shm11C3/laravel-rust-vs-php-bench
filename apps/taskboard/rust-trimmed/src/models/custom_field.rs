use laravel::db::{Builder, Json};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Project, Task};

/// What a custom field holds. Values are always stored as text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CustomFieldKind {
    Text,
    Number,
    Date,
    Select,
}

/// A field the project adds to its tasks. Only select fields have `options`.
#[model]
pub struct CustomField {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub kind: CustomFieldKind,
    pub options: Option<Json<Vec<String>>>,
    #[default]
    pub required: bool,
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub project: BelongsTo<Project>,
    #[has_many]
    pub values: HasMany<CustomFieldValue>,
}

impl CustomField {
    /// The project's fields, in order.
    pub fn of_project(project_id: i64) -> Builder<CustomField> {
        CustomField::query()
            .filter(CustomField::project_id.eq(project_id))
            .order_by(CustomField::position)
            .order_by(CustomField::id)
    }

    /// The choices of a select field; other kinds have none.
    pub fn choices(&self) -> &[String] {
        self.options.as_ref().map_or(&[], |options| options.as_slice())
    }
}

/// A task's value for one of its project's custom fields.
#[model]
pub struct CustomFieldValue {
    pub id: i64,
    pub task_id: i64,
    pub custom_field_id: i64,
    pub value: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub task: BelongsTo<Task>,
    #[belongs_to]
    pub custom_field: BelongsTo<CustomField>,
}

/// The `{id, name, kind, options}` shape the task list filters by.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CustomFieldRef {
    pub id: i64,
    pub name: String,
    pub kind: CustomFieldKind,
    pub options: Option<Vec<String>>,
}

impl From<&CustomField> for CustomFieldRef {
    fn from(field: &CustomField) -> Self {
        Self {
            id: field.id,
            name: field.name.clone(),
            kind: field.kind,
            options: field.options.as_ref().map(|options| options.to_vec()),
        }
    }
}

#[factory(CustomField)]
pub struct CustomFieldFactory;

impl CustomFieldFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<CustomField> {
        create!(CustomField {
            project: Project::factory(),
            name: fake.unique().word(),
            kind: CustomFieldKind::Text,
            position: 0,
        })
    }

    #[must_use]
    pub fn kind(self, kind: CustomFieldKind) -> Self {
        self.state(move |field, _| field.kind(kind))
    }

    #[must_use]
    pub fn select(self, options: &[&str]) -> Self {
        let options: Vec<String> = options.iter().map(|&option| option.to_owned()).collect();

        self.state(move |field, _| field.kind(CustomFieldKind::Select).options(Json(options.clone())))
    }

    #[must_use]
    pub fn required(self) -> Self {
        self.state(|field, _| field.required(true))
    }
}

#[factory(CustomFieldValue)]
pub struct CustomFieldValueFactory;

impl CustomFieldValueFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<CustomFieldValue> {
        create!(CustomFieldValue {
            task: Task::factory(),
            custom_field: CustomField::factory(),
            value: fake.word(),
        })
    }
}
