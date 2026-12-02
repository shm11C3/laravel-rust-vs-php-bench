use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{Label, Project, ProjectPolicy, TaskLabel, User};

#[laravel::input(fills = Label)]
#[validate(authenticated)]
pub struct LabelForm {
    #[validate(required, max_length(30))]
    name: String,
    #[validate(required, regex(r"\A#[0-9A-Fa-f]{6}\z"))]
    color: String,
}

#[derive(Serialize)]
struct LabelEntry {
    #[serde(flatten)]
    label: Label,
    tasks_count: u64,
}

pub async fn index(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::view, &project).await?;

    let labels = project.labels().order_by(Label::name).get().await?;
    let counts = TaskLabel::task_counts(&labels.iter().map(|label| label.id).collect::<Vec<_>>()).await?;
    let labels: Vec<LabelEntry> = labels
        .into_iter()
        .map(|label| LabelEntry {
            tasks_count: counts.get(&label.id).copied().unwrap_or(0),
            label,
        })
        .collect();

    Ok(inertia::render("Labels/Index", props! { project, labels }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    project: Project,
    Valid(input): Valid<LabelForm>,
) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    if Label::is_name_taken(project.id, &input.name, None).await? {
        invalid!(name => "The project already has a label with this name.");
    }

    create!(Label {
        project: &project,
        ..input
    })
    .await?;

    Ok(redirect!(index, &project).with("success", "Label created."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut label: Label,
    Valid(input): Valid<LabelForm>,
) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(label.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    if Label::is_name_taken(project.id, &input.name, Some(label.id)).await? {
        invalid!(name => "The project already has a label with this name.");
    }

    update!(label { ..input }).await?;

    Ok(redirect!(index, &project).with("success", "Label updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, label: Label) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(label.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    label.delete().await?;

    Ok(redirect!(index, &project).with("success", "Label deleted."))
}
