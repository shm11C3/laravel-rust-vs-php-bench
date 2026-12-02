use laravel::db::Builder;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::Sometimes;
use serde::Serialize;

use crate::http::resources::{TaskRef, TaskSummary};
use crate::models::{Comment, LabelRef, Organization, OrganizationPolicy, Project, Task, User, UserRef};
use crate::support::search::{self, EXCERPT_RADIUS, TaskKey};

/// How many results of each kind the page shows.
const LIMIT: u64 = 20;

#[laravel::query]
pub struct SearchQuery {
    q: Sometimes<Option<String>>,
}

#[derive(Serialize)]
struct ProjectRef {
    id: i64,
    key: String,
    name: String,
}

impl From<&Project> for ProjectRef {
    fn from(project: &Project) -> Self {
        Self {
            id: project.id,
            key: project.key.clone(),
            name: project.name.clone(),
        }
    }
}

#[derive(Serialize)]
struct TaskHit {
    #[serde(flatten)]
    task: TaskSummary,
    project: ProjectRef,
}

#[derive(Serialize)]
struct CommentHit {
    id: i64,
    excerpt: String,
    task: TaskRef,
    user: UserRef,
    created_at: Timestamp,
}

/// Searches the projects the user can see in the organization, archived ones included, newest
/// results first. Queries shorter than 2 or longer than 100 characters find nothing.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    organization: Organization,
    Query(query): Query<SearchQuery>,
) -> laravel::Result<Page> {
    user.authorize(OrganizationPolicy::view, &organization).await?;

    let role = organization.role_of(&user).await?.or_abort(404)?;
    // A query that was sent comes back trimmed, even when it's too short to search for...
    let q = match &query.q {
        Sometimes::Present(q) => Some(q.as_deref().unwrap_or_default().trim().to_owned()),
        Sometimes::Missing => None,
    };
    let term = q.as_deref().and_then(search::searchable);
    let visible = Project::visible_to(organization.id, &user, role);

    let (tasks, projects, comments) = match term {
        Some(term) => (
            tasks(&visible, term).await?,
            projects(&visible, term).await?,
            comments(&visible, term).await?,
        ),
        None => (Vec::new(), Vec::new(), Vec::new()),
    };

    Ok(inertia::render(
        "Search/Index",
        props! { organization, q, tasks, projects, comments },
    ))
}

/// Tasks whose title or description holds the term, or whose key it is, such as `WEB-12`.
async fn tasks(visible: &Builder<Project>, term: &str) -> laravel::Result<Vec<TaskHit>> {
    let mut matches = Task::title.contains(term) | Task::description.contains(term);

    if let Some(key) = TaskKey::parse(term) {
        let keyed = Project::query()
            .filter(Project::key.eq(key.project_key))
            .select_column(Project::id);

        matches |= Task::number.eq(key.number) & Task::project_id.is_in(keyed);
    }

    let tasks = Task::query()
        .filter(Task::project_id.is_in(visible.clone().select_column(Project::id)))
        .filter(matches)
        .with((Task::assignee, Task::project))
        .with_count((Task::subtasks, Task::comments))
        .order_by(Task::created_at.desc())
        .order_by(Task::id.desc())
        .limit(LIMIT)
        .get()
        .await?;
    let mut labels = LabelRef::of_tasks(tasks.iter().map(|task| task.id)).await?;

    Ok(tasks
        .iter()
        .map(|task| TaskHit {
            task: TaskSummary::new(task, &task.project, labels.remove(&task.id).unwrap_or_default()),
            project: ProjectRef::from(&*task.project),
        })
        .collect())
}

async fn projects(visible: &Builder<Project>, term: &str) -> laravel::Result<Vec<ProjectRef>> {
    let projects = visible
        .clone()
        .filter(Project::name.contains(term) | Project::key.contains(term))
        .order_by(Project::created_at.desc())
        .order_by(Project::id.desc())
        .limit(LIMIT)
        .get()
        .await?;

    Ok(projects.iter().map(ProjectRef::from).collect())
}

async fn comments(visible: &Builder<Project>, term: &str) -> laravel::Result<Vec<CommentHit>> {
    let tasks = Task::query()
        .filter(Task::project_id.is_in(visible.clone().select_column(Project::id)))
        .select_column(Task::id);

    let comments = Comment::query()
        .filter(Comment::task_id.is_in(tasks) & Comment::body.contains(term))
        .with((Comment::author, Comment::task.with(Task::project)))
        .order_by(Comment::created_at.desc())
        .order_by(Comment::id.desc())
        .limit(LIMIT)
        .get()
        .await?;

    Ok(comments
        .iter()
        .map(|comment| CommentHit {
            id: comment.id,
            excerpt: search::excerpt(&comment.body, term, EXCERPT_RADIUS),
            task: TaskRef::new(&comment.task, &comment.task.project),
            user: UserRef::from(&*comment.author),
            created_at: comment.created_at,
        })
        .collect())
}
