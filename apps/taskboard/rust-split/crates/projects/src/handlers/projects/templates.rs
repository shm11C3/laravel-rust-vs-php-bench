use laravel::db::Json;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidatesRequest};
use taskboard_core::models::{LabelRef, Priority, Project, ProjectPolicy, TaskTemplate, User};
use taskboard_http::forms;
use taskboard_http::rules::ProjectLabels;

#[laravel::input]
pub struct TemplateForm {
    #[validate(required, max_length(50))]
    name: String,
    #[validate(required, max_length(200))]
    title: String,
    #[validate(max_length(20000))]
    description: Option<String>,
    priority: Option<Priority>,
    #[validate(min_value(1), max_value(100_000))]
    estimate_minutes: Option<i32>,
    #[validate(max_items(100))]
    label_ids: Option<Vec<i64>>,
    #[validate(max_items(50), each(required, max_length(500)))]
    checklist: Option<Vec<String>>,
}

impl ValidatesRequest for TemplateForm {
    /// The project's task writers only, checked before the input is.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let (user, project) = forms::submitter_and_project(request).await?;

        user.authorize(ProjectPolicy::write_tasks, &project).await?;

        Ok(true)
    }

    /// The name must be free in the project, and the labels must be the project's.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let (_, project) = forms::submitter_and_project(request).await?;
        let mut unique = Rule::unique(TaskTemplate::name)
            .filter(TaskTemplate::project_id.eq(project.id))
            .message("The project already has a template with this name.");

        if let Some(id) = forms::routed_id(request, "task_template") {
            unique = unique.ignore(id);
        }

        Ok(rules
            .field("name", [unique])
            .field("label_ids", [Rule::custom(ProjectLabels { project_id: project.id })]))
    }
}

impl TemplateForm {
    /// The chosen labels without repeats, in the order they were sent.
    fn label_ids(&self) -> Vec<i64> {
        let mut label_ids: Vec<i64> = Vec::new();

        for &id in self.label_ids.iter().flatten() {
            if !label_ids.contains(&id) {
                label_ids.push(id);
            }
        }

        label_ids
    }
}

pub async fn index(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::view, &project).await?;

    let templates = project
        .task_templates()
        .order_by(TaskTemplate::name)
        .order_by(TaskTemplate::id)
        .get()
        .await?;
    let labels = LabelRef::all_in(project.id).await?;

    Ok(inertia::render(
        "Templates/Index",
        props! { project, templates, labels },
    ))
}

pub async fn store(project: Project, Valid(input): Valid<TemplateForm>) -> laravel::Result<Redirect> {
    let label_ids = input.label_ids();

    create!(TaskTemplate {
        project: &project,
        name: input.name,
        title: input.title,
        description: input.description,
        priority: input.priority.unwrap_or_default(),
        estimate_minutes: input.estimate_minutes,
        label_ids: Json(label_ids),
        checklist: Json(input.checklist.unwrap_or_default()),
    })
    .await?;

    Ok(redirect!(index, &project).with("success", "Template created."))
}

pub async fn update(mut task_template: TaskTemplate, Valid(input): Valid<TemplateForm>) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task_template.project_id).await?;
    let label_ids = input.label_ids();

    update!(task_template {
        name: input.name,
        title: input.title,
        description: input.description,
        priority: input.priority.unwrap_or_default(),
        estimate_minutes: input.estimate_minutes,
        label_ids: Json(label_ids),
        checklist: Json(input.checklist.unwrap_or_default()),
    })
    .await?;

    Ok(redirect!(index, &project).with("success", "Template updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    task_template: TaskTemplate,
) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task_template.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    task_template.delete().await?;

    Ok(redirect!(index, &project).with("success", "Template deleted."))
}
