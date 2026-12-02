#![allow(dead_code)]
use laravel::model::{BelongsTo, BelongsToMany, HasMany, model};

#[model]
pub struct Activity {
    pub id: i64,
    pub organization_id: i64,
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    pub project_id: Option<i64>,
    #[belongs_to]
    pub project: BelongsTo<Option<Project>>,
    pub task_id: Option<i64>,
    #[belongs_to]
    pub task: BelongsTo<Option<Task>>,
    pub user_id: i64,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[model]
pub struct ApiToken {
    pub id: i64,
    pub user_id: i64,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[model]
pub struct Attachment {
    pub id: i64,
    pub task_id: i64,
    #[belongs_to]
    pub task: BelongsTo<Task>,
    pub user_id: i64,
    #[belongs_to(foreign_key = "user_id")]
    pub uploader: BelongsTo<User>,
}

#[model]
pub struct AuditLog {
    pub id: i64,
    pub organization_id: i64,
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    pub user_id: Option<i64>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
    pub subject_id: i64,
}

#[model]
pub struct AutomationRule {
    pub id: i64,
    pub organization_id: i64,
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    pub project_id: i64,
    #[belongs_to]
    pub project: BelongsTo<Project>,
}

#[model]
pub struct ChecklistItem {
    pub id: i64,
    pub task_id: i64,
    #[belongs_to]
    pub task: BelongsTo<Task>,
}

#[model]
pub struct Column {
    pub id: i64,
    pub project_id: i64,
    #[belongs_to]
    pub project: BelongsTo<Project>,
    #[has_many]
    pub tasks: HasMany<Task>,
}

#[model]
pub struct Comment {
    pub id: i64,
    pub task_id: i64,
    #[belongs_to]
    pub task: BelongsTo<Task>,
    pub user_id: i64,
    #[belongs_to(foreign_key = "user_id")]
    pub author: BelongsTo<User>,
    #[has_many]
    pub mentions: HasMany<Mention>,
}

#[model]
pub struct CustomField {
    pub id: i64,
    pub project_id: i64,
    #[belongs_to]
    pub project: BelongsTo<Project>,
    #[has_many]
    pub values: HasMany<CustomFieldValue>,
}

#[model]
pub struct CustomFieldValue {
    pub id: i64,
    pub task_id: i64,
    #[belongs_to]
    pub task: BelongsTo<Task>,
    pub custom_field_id: i64,
    #[belongs_to]
    pub custom_field: BelongsTo<CustomField>,
}

#[model]
pub struct Invitation {
    pub id: i64,
    pub organization_id: i64,
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    pub invited_by_id: i64,
    #[belongs_to(foreign_key = "invited_by_id")]
    pub inviter: BelongsTo<User>,
}

#[model]
pub struct Label {
    pub id: i64,
    pub project_id: i64,
    #[belongs_to]
    pub project: BelongsTo<Project>,
    #[belongs_to_many(table = "task_labels")]
    pub tasks: BelongsToMany<Task>,
}

#[model]
pub struct Membership {
    pub id: i64,
    pub organization_id: i64,
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    pub user_id: i64,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[model]
pub struct Mention {
    pub id: i64,
    pub comment_id: i64,
    #[belongs_to]
    pub comment: BelongsTo<Comment>,
    pub user_id: i64,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[model]
pub struct Milestone {
    pub id: i64,
    pub project_id: i64,
    #[belongs_to]
    pub project: BelongsTo<Project>,
    #[has_many]
    pub tasks: HasMany<Task>,
    #[has_many]
    pub done_tasks: HasMany<Task>,
}

#[model]
pub struct Organization {
    pub id: i64,
    #[has_many]
    pub memberships: HasMany<Membership>,
    #[belongs_to_many(table = "memberships")]
    pub members: BelongsToMany<User>,
    #[has_many]
    pub projects: HasMany<Project>,
    #[has_many]
    pub invitations: HasMany<Invitation>,
    #[has_many]
    pub webhooks: HasMany<Webhook>,
    #[has_many]
    pub automation_rules: HasMany<AutomationRule>,
    #[has_many]
    pub audit_logs: HasMany<AuditLog>,
}

#[model]
pub struct Project {
    pub id: i64,
    pub organization_id: i64,
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    pub lead_id: Option<i64>,
    #[belongs_to(foreign_key = "lead_id")]
    pub lead: BelongsTo<Option<User>>,
    #[has_many]
    pub columns: HasMany<Column>,
    #[has_many]
    pub tasks: HasMany<Task>,
    #[has_many]
    pub open_tasks: HasMany<Task>,
    #[has_many]
    pub labels: HasMany<Label>,
    #[has_many]
    pub milestones: HasMany<Milestone>,
    #[has_many]
    pub task_templates: HasMany<TaskTemplate>,
    #[has_many]
    pub custom_fields: HasMany<CustomField>,
    #[has_many]
    pub project_members: HasMany<ProjectMember>,
    #[belongs_to_many(table = "project_members")]
    pub members: BelongsToMany<User>,
}

#[model]
pub struct ProjectMember {
    pub id: i64,
    pub project_id: i64,
    #[belongs_to]
    pub project: BelongsTo<Project>,
    pub user_id: i64,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[model]
pub struct SavedFilter {
    pub id: i64,
    pub user_id: i64,
    #[belongs_to]
    pub user: BelongsTo<User>,
    pub project_id: i64,
    #[belongs_to]
    pub project: BelongsTo<Project>,
}

#[model]
pub struct Task {
    pub id: i64,
    pub project_id: i64,
    #[belongs_to]
    pub project: BelongsTo<Project>,
    pub column_id: i64,
    #[belongs_to]
    pub column: BelongsTo<Column>,
    pub assignee_id: Option<i64>,
    #[belongs_to(foreign_key = "assignee_id")]
    pub assignee: BelongsTo<Option<User>>,
    pub reporter_id: Option<i64>,
    #[belongs_to(foreign_key = "reporter_id")]
    pub reporter: BelongsTo<Option<User>>,
    pub parent_id: Option<i64>,
    #[belongs_to(foreign_key = "parent_id")]
    pub parent: BelongsTo<Option<Task>>,
    #[has_many(foreign_key = "parent_id")]
    pub subtasks: HasMany<Task>,
    pub milestone_id: Option<i64>,
    #[belongs_to]
    pub milestone: BelongsTo<Option<Milestone>>,
    #[has_many]
    pub dependencies: HasMany<TaskDependency>,
    #[has_many(foreign_key = "blocked_by_id")]
    pub dependents: HasMany<TaskDependency>,
    #[belongs_to_many(table = "task_labels")]
    pub labels: BelongsToMany<Label>,
    #[has_many]
    pub checklist_items: HasMany<ChecklistItem>,
    #[has_many]
    pub comments: HasMany<Comment>,
    #[has_many]
    pub attachments: HasMany<Attachment>,
    #[has_many]
    pub time_entries: HasMany<TimeEntry>,
    #[has_many]
    pub watchers: HasMany<Watcher>,
    #[has_many]
    pub custom_field_values: HasMany<CustomFieldValue>,
}

#[model]
pub struct TaskDependency {
    pub id: i64,
    pub task_id: i64,
    #[belongs_to]
    pub task: BelongsTo<Task>,
    pub blocked_by_id: i64,
    #[belongs_to(foreign_key = "blocked_by_id")]
    pub blocker: BelongsTo<Task>,
}

#[model]
pub struct TaskTemplate {
    pub id: i64,
    pub project_id: i64,
    #[belongs_to]
    pub project: BelongsTo<Project>,
}

#[model]
pub struct TimeEntry {
    pub id: i64,
    pub task_id: i64,
    #[belongs_to]
    pub task: BelongsTo<Task>,
    pub user_id: i64,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[model]
pub struct User {
    pub id: i64,
    #[has_many]
    pub memberships: HasMany<Membership>,
    #[has_many(foreign_key = "assignee_id")]
    pub assigned_tasks: HasMany<Task>,
    #[has_many]
    pub notifications: HasMany<UserNotification>,
    #[has_many]
    pub api_tokens: HasMany<ApiToken>,
}

#[model]
pub struct UserNotification {
    pub id: i64,
    pub user_id: i64,
    #[belongs_to]
    pub user: BelongsTo<User>,
    pub task_id: Option<i64>,
    #[belongs_to]
    pub task: BelongsTo<Option<Task>>,
}

#[model]
pub struct Watcher {
    pub id: i64,
    pub task_id: i64,
    #[belongs_to]
    pub task: BelongsTo<Task>,
    pub user_id: i64,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[model]
pub struct Webhook {
    pub id: i64,
    pub organization_id: i64,
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[has_many]
    pub deliveries: HasMany<WebhookDelivery>,
}

#[model]
pub struct WebhookDelivery {
    pub id: i64,
    pub webhook_id: i64,
    #[belongs_to]
    pub webhook: BelongsTo<Webhook>,
}

