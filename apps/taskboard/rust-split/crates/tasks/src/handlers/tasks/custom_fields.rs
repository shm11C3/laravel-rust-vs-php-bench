use std::collections::BTreeMap;

use laravel::prelude::*;
use laravel::validation::{InvalidInput, ValidatesRequest};
use serde_json::Value;
use taskboard_core::models::{CustomField, ProjectPolicy, Task, User};
use taskboard_core::support::custom_fields;
use taskboard_domain::actions;
use taskboard_http::forms;

use crate::handlers::tasks;

/// New values by field ID. Fields left out keep their values, and `null` or `""` clears one.
#[laravel::input]
pub struct CustomFieldValues {
    #[validate(present)]
    values: BTreeMap<String, Value>,
}

impl ValidatesRequest for CustomFieldValues {
    /// The task's writers only, checked before the input is.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let (user, project) = forms::submitter_and_project(request).await?;

        user.authorize(ProjectPolicy::write_tasks, &project).await?;

        Ok(true)
    }
}

/// Checks every value against its field and saves them all, or none when one doesn't fit.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    task: Task,
    Valid(input): Valid<CustomFieldValues>,
) -> laravel::Result<Redirect> {
    let fields = CustomField::of_project(task.project_id).get().await?;
    let mut errors = InvalidInput::new();
    let mut values = BTreeMap::new();

    for (key, value) in &input.values {
        let Some(field) = fields.iter().find(|field| field.id.to_string() == *key) else {
            errors.add(format!("values.{key}"), "The selected field is invalid.");

            continue;
        };

        match custom_fields::value(field.kind, field.choices(), field.required, value) {
            Ok(value) => {
                values.insert(field.id, value);
            }
            Err(message) => {
                errors.add(format!("values.{key}"), message);
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    actions::tasks::set_custom_fields(&task, &fields, &values, &user).await?;

    Ok(redirect!(tasks::show, &task).with("success", "Custom fields updated."))
}
