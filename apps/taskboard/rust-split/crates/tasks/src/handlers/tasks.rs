pub mod attachments;
pub mod checklist_items;
pub mod comments;
pub mod custom_fields;
pub mod dependencies;
pub mod subtasks;
pub mod time_entries;

use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::validation::{Rules, Sometimes, ValidatesRequest};
use serde::Serialize;
use taskboard_core::models::{
    Activity, Attachment, ChecklistItem, Column, Comment, LabelRef, MilestoneRef, Priority, Project, ProjectPolicy,
    Recurrence, Task, TimeEntry, User, UserRef, Watcher,
};
use taskboard_domain::actions;
use taskboard_http::forms;
use taskboard_http::resources::{ActivityEntry, DependencyEntry, TaskDetail, TaskSummary};
use taskboard_projects::handlers::projects;

const ACTIVITY_LIMIT: u64 = 20;

#[laravel::input(fills = Task)]
pub struct TaskChanges {
    #[validate(required, max_length(200))]
    title: String,
    #[validate(max_length(20000))]
    description: Option<String>,
    #[serde(default)]
    priority: Priority,
    due_on: Option<Date>,
    #[validate(min_value(1), max_value(100_000))]
    estimate_minutes: Option<i32>,
    #[serde(default)]
    recurrence: Recurrence,
    /// Left out, the task keeps its milestone; `null` takes it out of the milestone.
    milestone_id: Sometimes<Option<i64>>,
}

impl ValidatesRequest for TaskChanges {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    /// A milestone must be one of the task's project.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let (_, project) = forms::submitter_and_project(request).await?;

        Ok(rules.field("milestone_id", [forms::milestone_of(&project)]))
    }
}

#[derive(Serialize)]
struct CommentRow {
    id: i64,
    body: String,
    user: UserRef,
    edited_at: Option<Timestamp>,
    created_at: Timestamp,
    can_edit: bool,
}

#[derive(Serialize)]
struct AttachmentRow {
    id: i64,
    filename: String,
    mime: String,
    size: i64,
    user: UserRef,
    created_at: Timestamp,
    can_delete: bool,
}

#[derive(Serialize)]
struct Abilities {
    update: bool,
    comment: bool,
}

/// Which of the comments, attachments, and time entries on a project page the user may change.
pub struct ContributionAccess {
    user_id: i64,
    own: bool,
    others: bool,
}

impl ContributionAccess {
    pub async fn of(user: &User, project: &Project) -> laravel::Result<Self> {
        // No user has ID 0, so this asks whether the user may change someone else's work...
        let others = user.can(ProjectPolicy::change_contribution, (project, &0)).await?;
        let own = user
            .can(ProjectPolicy::change_contribution, (project, &user.id))
            .await?;

        Ok(Self {
            user_id: user.id,
            own,
            others,
        })
    }

    pub fn allows(&self, author_id: i64) -> bool {
        if author_id == self.user_id {
            self.own
        } else {
            self.others
        }
    }
}

pub async fn show(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Page> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::view, &project).await?;

    let access = ContributionAccess::of(&user, &project).await?;
    let detail = TaskDetail::load(&project, task.id).await?;
    let subtasks = TaskSummary::load(&project, task.subtasks().order_by(Task::number)).await?;
    let checklist_items = task
        .checklist_items()
        .order_by(ChecklistItem::position)
        .order_by(ChecklistItem::id)
        .get()
        .await?;
    let comments = comment_rows(&task, &access).await?;
    let attachments = attachment_rows(&task, &access).await?;
    let time_total_minutes: i64 = task.time_entries().sum(TimeEntry::minutes).await?.unwrap_or(0);
    let watchers =
        UserRef::all_of(User::query().filter(User::id.is_in(task.watchers().select_column(Watcher::user_id)))).await?;
    let is_watching = watchers.iter().any(|watcher| watcher.id == user.id);
    let labels = LabelRef::all_in(project.id).await?;
    let columns = project
        .columns()
        .order_by(Column::position)
        .order_by(Column::id)
        .get()
        .await?;
    let members = UserRef::all_of(project.assignees()).await?;
    let milestones = MilestoneRef::open_in(project.id).await?;
    let blocked_by = DependencyEntry::load(&task, &project, false).await?;
    let blocking = DependencyEntry::load(&task, &project, true).await?;
    let activities = activity_rows(&task, &project).await?;
    let custom_fields = detail.custom_fields.clone();

    let can = Abilities {
        update: user.can(ProjectPolicy::write_tasks, &project).await?,
        comment: user.can(ProjectPolicy::comment, &project).await?,
    };

    Ok(inertia::render(
        "Tasks/Show",
        props! {
            task => detail,
            project,
            subtasks,
            checklist_items,
            comments,
            attachments,
            time_total_minutes,
            watchers,
            is_watching,
            labels,
            columns,
            members,
            milestones,
            blocked_by,
            blocking,
            custom_fields,
            activities,
            can,
        },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Page> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    let detail = TaskDetail::load(&project, task.id).await?;
    let members = UserRef::all_of(project.assignees()).await?;
    let labels = LabelRef::all_in(project.id).await?;
    let milestones = MilestoneRef::open_in(project.id).await?;

    Ok(inertia::render(
        "Tasks/Edit",
        props! { task => detail, project, members, labels, milestones },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut task: Task,
    Valid(input): Valid<TaskChanges>,
) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    let before = task.clone();

    update!(task { ..input }).await?;

    actions::tasks::updated(&before, &task, &user).await?;

    Ok(redirect!(show, &task).with("success", "Task updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(task.project_id).await?;

    user.authorize(ProjectPolicy::write_tasks, &project).await?;

    actions::tasks::delete(task).await?;

    Ok(redirect!(projects::show, &project).with("success", "Task deleted."))
}

async fn comment_rows(task: &Task, access: &ContributionAccess) -> laravel::Result<Vec<CommentRow>> {
    let comments = task
        .comments()
        .with(Comment::author)
        .order_by(Comment::created_at)
        .order_by(Comment::id)
        .get()
        .await?;

    Ok(comments
        .into_iter()
        .map(|comment| CommentRow {
            can_edit: access.allows(comment.user_id),
            user: UserRef::from(&*comment.author),
            id: comment.id,
            body: comment.body,
            edited_at: comment.edited_at,
            created_at: comment.created_at,
        })
        .collect())
}

async fn attachment_rows(task: &Task, access: &ContributionAccess) -> laravel::Result<Vec<AttachmentRow>> {
    let attachments = task
        .attachments()
        .with(Attachment::uploader)
        .order_by(Attachment::created_at)
        .order_by(Attachment::id)
        .get()
        .await?;

    Ok(attachments
        .into_iter()
        .map(|attachment| AttachmentRow {
            can_delete: access.allows(attachment.user_id),
            user: UserRef::from(&*attachment.uploader),
            id: attachment.id,
            filename: attachment.filename,
            mime: attachment.mime,
            size: attachment.size,
            created_at: attachment.created_at,
        })
        .collect())
}

async fn activity_rows(task: &Task, project: &Project) -> laravel::Result<Vec<ActivityEntry>> {
    let activities = Activity::query()
        .filter(Activity::task_id.eq(task.id))
        .with((Activity::user, Activity::task))
        .order_by(Activity::created_at.desc())
        .order_by(Activity::id.desc())
        .limit(ACTIVITY_LIMIT)
        .get()
        .await?;

    Ok(activities
        .iter()
        .map(|activity| ActivityEntry::new(activity, project))
        .collect())
}
