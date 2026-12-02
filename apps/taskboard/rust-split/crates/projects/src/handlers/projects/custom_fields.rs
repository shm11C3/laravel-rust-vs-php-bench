use laravel::db::{self, Json};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, Sometimes, ValidatesRequest};
use serde_json::Value;
use taskboard_core::models::{CustomField, CustomFieldKind, CustomFieldValue, Project, ProjectPolicy, User};
use taskboard_core::support::positions;
use taskboard_http::forms;
use taskboard_http::rules::DistinctItem;

/// `options` is only read for select fields; other kinds store none.
#[laravel::input]
pub struct NewCustomField {
    #[validate(required, max_length(50))]
    name: String,
    #[validate(required)]
    kind: CustomFieldKind,
    #[serde(default)]
    options: Value,
    #[serde(default)]
    required: bool,
}

/// Like a new field, except that the kind stays and leaving out `required` keeps it.
#[laravel::input]
pub struct CustomFieldChanges {
    #[validate(required, max_length(50))]
    name: String,
    #[serde(default)]
    options: Value,
    required: Sometimes<bool>,
}

impl ValidatesRequest for NewCustomField {
    /// The project's managers only, checked before the input is.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        authorize(request).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let (_, project) = forms::submitter_and_project(request).await?;

        Ok(field_rules(rules, &project, None, self.kind, &self.options))
    }
}

impl ValidatesRequest for CustomFieldChanges {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        authorize(request).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let (_, project) = forms::submitter_and_project(request).await?;
        let field: CustomField = request.model("custom_field").await?;

        Ok(field_rules(rules, &project, Some(field.id), field.kind, &self.options))
    }
}

pub async fn index(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::view, &project).await?;

    let fields = CustomField::of_project(project.id).get().await?;

    Ok(inertia::render("CustomFields/Index", props! { project, fields }))
}

/// Adds the field after the project's others.
pub async fn store(project: Project, Valid(input): Valid<NewCustomField>) -> laravel::Result<Redirect> {
    let position = i32::try_from(project.custom_fields().count().await?)?;
    let options = options(input.kind, input.options)?;

    create!(CustomField {
        project: &project,
        name: input.name,
        kind: input.kind,
        options,
        required: input.required,
        position,
    })
    .await?;

    Ok(redirect!(index, &project).with("success", "Custom field added."))
}

/// Values that used a removed option are removed with it.
pub async fn update(
    mut custom_field: CustomField,
    Valid(input): Valid<CustomFieldChanges>,
) -> laravel::Result<Redirect> {
    let options = options(custom_field.kind, input.options)?;
    let required = input.required.present().copied().unwrap_or(custom_field.required);

    db::transaction(async |_| {
        update!(custom_field {
            name: input.name,
            options,
            required,
        })
        .await?;

        if let Some(options) = &custom_field.options {
            custom_field
                .values()
                .filter(CustomFieldValue::value.is_not_in(options.as_slice()))
                .delete()
                .await?;
        }

        Ok(())
    })
    .await?;

    Ok(redirect!(index, custom_field.project_id).with("success", "Custom field updated."))
}

/// Removes the field with its values and closes the gap it leaves.
pub async fn destroy(Authenticated(user): Authenticated<User>, custom_field: CustomField) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(custom_field.project_id).await?;

    user.authorize(ProjectPolicy::update, &project).await?;

    let ordered = CustomField::of_project(project.id).pluck(CustomField::id).await?;
    let remaining = positions::remove(&ordered, custom_field.id);

    db::transaction(async |_| {
        custom_field.delete().await?;

        for (position, id) in (0..).zip(remaining) {
            update!(CustomField::query().filter(CustomField::id.eq(id) & CustomField::position.ne(position)) {
                position
            })
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(redirect!(index, &project).with("success", "Custom field deleted."))
}

async fn authorize(request: &Request) -> laravel::Result<bool> {
    let (user, project) = forms::submitter_and_project(request).await?;

    user.authorize(ProjectPolicy::update, &project).await?;

    Ok(true)
}

/// The name is unique in the project, and a select field needs 1–50 distinct options of up to 50
/// characters each.
fn field_rules(
    rules: Rules,
    project: &Project,
    field_id: Option<i64>,
    kind: CustomFieldKind,
    options: &Value,
) -> Rules {
    let unique = Rule::unique(CustomField::name).filter(CustomField::project_id.eq(project.id));
    let mut rules = rules.field(
        "name",
        [match field_id {
            Some(id) => unique.ignore(id),
            None => unique,
        }],
    );

    if kind != CustomFieldKind::Select {
        return rules;
    }

    rules = rules.field(
        "options",
        [Rule::required(), Rule::list(), Rule::min_items(1), Rule::max_items(50)],
    );

    for index in 0..options.as_array().map_or(0, Vec::len) {
        rules = rules.field(
            format!("options.{index}"),
            [
                Rule::required(),
                Rule::string(),
                Rule::max_length(50),
                Rule::custom(DistinctItem),
            ],
        );
    }

    rules
}

/// The options a field of `kind` stores: the validated list for a select field, none otherwise.
fn options(kind: CustomFieldKind, options: Value) -> serde_json::Result<Option<Json<Vec<String>>>> {
    if kind == CustomFieldKind::Select {
        Ok(Some(Json(serde_json::from_value(options)?)))
    } else {
        Ok(None)
    }
}
