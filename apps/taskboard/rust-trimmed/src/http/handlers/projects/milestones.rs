use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidatesRequest};

use crate::http::forms;
use crate::http::resources::{MilestoneEntry, TaskSummary};
use crate::models::{LabelRef, Milestone, Project, ProjectPolicy, Task, User};
use crate::support::milestones::{self, BurndownTask};

#[laravel::input(fills = Milestone)]
pub struct MilestoneForm {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(max_length(2000))]
    description: Option<String>,
    starts_on: Option<Date>,
    due_on: Option<Date>,
}

impl ValidatesRequest for MilestoneForm {
    /// The project's task writers only, checked before the input is.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let (user, project) = forms::submitter_and_project(request).await?;

        user.authorize(ProjectPolicy::write_tasks, &project).await?;

        Ok(true)
    }

    /// The name must be free in the project, and the due date, when both dates are given, must
    /// not come before the start.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let (_, project) = forms::submitter_and_project(request).await?;
        let mut unique = Rule::unique(Milestone::name)
            .filter(Milestone::project_id.eq(project.id))
            .message("The project already has a milestone with this name.");

        if let Some(id) = forms::routed_id(request, "milestone") {
            unique = unique.ignore(id);
        }

        let rules = rules.field("name", [unique]);

        if self.starts_on.is_none() || self.due_on.is_none() {
            return Ok(rules);
        }

        Ok(rules.field(
            "due_on",
            [Rule::after_or_equal("starts_on").message("The due date must not be before the start date.")],
        ))
    }
}

/// The project's milestones with their progress, open ones first.
pub async fn index(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::view, &project).await?;

    let milestones: Vec<MilestoneEntry> = Milestone::listed_in(project.id)
        .with_count((Milestone::tasks, Milestone::done_tasks))
        .get()
        .await?
        .into_iter()
        .map(MilestoneEntry::new)
        .collect();

    Ok(inertia::render("Milestones/Index", props! { project, milestones }))
}

pub async fn store(project: Project, Valid(input): Valid<MilestoneForm>) -> laravel::Result<Redirect> {
    create!(Milestone {
        project: &project,
        ..input
    })
    .await?;

    Ok(redirect!(index, &project).with("success", "Milestone created."))
}

/// The milestone with its tasks by number and a burndown of its open tasks, by day in the
/// viewer's timezone.
pub async fn show(Authenticated(user): Authenticated<User>, mut milestone: Milestone) -> laravel::Result<Page> {
    let project = Project::find_or_fail(milestone.project_id).await?;

    user.authorize(ProjectPolicy::view, &project).await?;

    milestone.load_count((Milestone::tasks, Milestone::done_tasks)).await?;

    let tasks = milestone
        .tasks()
        .with(Task::assignee)
        .with_count((Task::subtasks, Task::comments))
        .order_by(Task::number)
        .get()
        .await?;
    let mut labels = LabelRef::of_tasks(tasks.iter().map(|task| task.id)).await?;

    let lives: Vec<BurndownTask> = tasks
        .iter()
        .map(|task| BurndownTask {
            created_on: user.local_date(task.created_at),
            completed_on: task.completed_at.map(|at| user.local_date(at)),
        })
        .collect();
    let burndown = milestones::burndown(milestone.starts_on, milestone.due_on, user.today(), &lives);
    let tasks: Vec<TaskSummary> = tasks
        .iter()
        .map(|task| TaskSummary::new(task, &project, labels.remove(&task.id).unwrap_or_default()))
        .collect();
    let milestone = MilestoneEntry::new(milestone);

    Ok(inertia::render(
        "Milestones/Show",
        props! { project, milestone, tasks, burndown },
    ))
}

pub async fn update(mut milestone: Milestone, Valid(input): Valid<MilestoneForm>) -> laravel::Result<Redirect> {
    update!(milestone { ..input }).await?;

    Ok(redirect!(show, &milestone).with("success", "Milestone updated."))
}

/// Deletes the milestone. Its tasks stay; the foreign key takes them out of it.
pub async fn destroy(Authenticated(user): Authenticated<User>, milestone: Milestone) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(milestone.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    milestone.delete().await?;

    Ok(redirect!(index, &project).with("success", "Milestone deleted."))
}
