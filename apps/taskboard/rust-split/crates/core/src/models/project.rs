use std::collections::HashMap;

use laravel::auth::{Access, policy};
use laravel::db::Builder;
use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{
    Column, CustomField, Label, Membership, Milestone, Organization, ProjectMember, Role, Task, TaskTemplate, User,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Organization,
    Private,
}

#[model]
pub struct Project {
    pub id: i64,
    pub organization_id: i64,
    pub key: String,
    pub name: String,
    pub description: Option<String>,
    pub visibility: Visibility,
    pub lead_id: Option<i64>,
    #[default]
    pub next_task_number: i32,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to(foreign_key = "lead_id")]
    pub lead: BelongsTo<Option<User>>,
    #[has_many]
    pub columns: HasMany<Column>,
    #[has_many]
    pub tasks: HasMany<Task>,
    #[has_many(filter = Task::completed_at.is_null())]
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

impl Project {
    pub fn is_archived(&self) -> bool {
        self.archived_at.is_some()
    }

    pub fn is_led_by(&self, user: &User) -> bool {
        self.lead_id == Some(user.id)
    }

    /// What the audit log records about the project itself.
    pub fn audit_summary(&self) -> serde_json::Value {
        serde_json::json!({ "key": self.key, "name": self.name })
    }

    /// The organization's projects that someone with `role` may see: admins see every project,
    /// everyone else sees organization-wide projects and the private ones they've joined.
    pub fn visible_to(organization_id: i64, user: &User, role: Role) -> Builder<Project> {
        let projects = Project::query().filter(Project::organization_id.eq(organization_id));

        if role >= Role::Admin {
            return projects;
        }

        let joined = ProjectMember::query()
            .filter(ProjectMember::user_id.eq(user.id))
            .select_column(ProjectMember::project_id);

        projects.filter(Project::visibility.eq(Visibility::Organization) | Project::id.is_in(joined))
    }

    /// Every project the user can see, across all their organizations.
    pub fn visible_anywhere_to(user: &User) -> Builder<Project> {
        let memberships = Membership::query().filter(Membership::user_id.eq(user.id));
        let organizations = memberships.clone().select_column(Membership::organization_id);
        let administered = memberships
            .filter(Membership::role.is_in([Role::Admin, Role::Owner]))
            .select_column(Membership::organization_id);
        let joined = ProjectMember::query()
            .filter(ProjectMember::user_id.eq(user.id))
            .select_column(ProjectMember::project_id);

        Project::query()
            .filter(Project::organization_id.is_in(organizations))
            .filter(
                Project::visibility.eq(Visibility::Organization)
                    | Project::organization_id.is_in(administered)
                    | Project::id.is_in(joined),
            )
    }

    /// The users who can see the project: every organization member, or for a private project
    /// its members and the organization's admins.
    pub fn viewers(&self) -> Builder<User> {
        let mut memberships = Membership::query().filter(Membership::organization_id.eq(self.organization_id));

        if self.visibility == Visibility::Private {
            let joined = ProjectMember::query()
                .filter(ProjectMember::project_id.eq(self.id))
                .select_column(ProjectMember::user_id);

            memberships = memberships
                .filter(Membership::role.is_in([Role::Admin, Role::Owner]) | Membership::user_id.is_in(joined));
        }

        User::query().filter(User::id.is_in(memberships.select_column(Membership::user_id)))
    }

    /// The users who can be given the project's tasks: its viewers, except the organization's guests.
    pub fn assignees(&self) -> Builder<User> {
        let guests = Membership::query()
            .filter(Membership::organization_id.eq(self.organization_id) & Membership::role.eq(Role::Guest))
            .select_column(Membership::user_id);

        self.viewers().filter(User::id.is_not_in(guests))
    }

    /// The IDs of the people who can be given the project's tasks, by lowercase email.
    pub async fn assignee_ids_by_email(&self) -> laravel::Result<HashMap<String, i64>> {
        let assignees = self.assignees().get().await?;

        Ok(assignees
            .into_iter()
            .map(|user| (user.email.to_lowercase(), user.id))
            .collect())
    }

    pub async fn can_be_assigned(&self, user_id: i64) -> laravel::Result<bool> {
        self.assignees().filter(User::id.eq(user_id)).exists().await
    }

    /// The user's organization role, or `None` when the project is hidden from them.
    pub async fn viewer_role(&self, user: &User) -> laravel::Result<Option<Role>> {
        let Some(role) = Membership::role_in(self.organization_id, user).await? else {
            return Ok(None);
        };

        if self.visibility == Visibility::Organization || role >= Role::Admin {
            return Ok(Some(role));
        }

        let joined = ProjectMember::query()
            .filter(ProjectMember::project_id.eq(self.id) & ProjectMember::user_id.eq(user.id))
            .exists()
            .await?;

        Ok(joined.then_some(role))
    }
}

/// Hidden projects answer `404`; archived projects refuse writes with `403` before roles are
/// considered, except for archiving itself.
pub struct ProjectPolicy;

#[policy]
impl ProjectPolicy {
    pub async fn view(user: &User, project: &Project) -> laravel::Result<Access> {
        Ok(Role::at_least(project.viewer_role(user).await?, Role::Guest))
    }

    pub async fn view_reports(user: &User, project: &Project) -> laravel::Result<Access> {
        Ok(Role::at_least(project.viewer_role(user).await?, Role::Member))
    }

    pub async fn comment(user: &User, project: &Project) -> laravel::Result<Access> {
        let role = project.viewer_role(user).await?;

        Ok(Self::writable(role, project).unwrap_or_else(|| Role::at_least(role, Role::Guest)))
    }

    pub async fn write_tasks(user: &User, project: &Project) -> laravel::Result<Access> {
        let role = project.viewer_role(user).await?;

        Ok(Self::writable(role, project).unwrap_or_else(|| Role::at_least(role, Role::Member)))
    }

    /// Changing a comment, attachment, or time entry: its author may, and so may admins.
    pub async fn change_contribution(user: &User, project: &Project, author_id: &i64) -> laravel::Result<Access> {
        let role = project.viewer_role(user).await?;

        Ok(Self::writable(role, project).unwrap_or_else(|| {
            if *author_id == user.id {
                Access::allow()
            } else {
                Role::at_least(role, Role::Admin)
            }
        }))
    }

    pub async fn update(user: &User, project: &Project) -> laravel::Result<Access> {
        let role = project.viewer_role(user).await?;

        Ok(Self::writable(role, project).unwrap_or_else(|| Self::manages(role, user, project)))
    }

    pub async fn archive(user: &User, project: &Project) -> laravel::Result<Access> {
        let role = project.viewer_role(user).await?;

        Ok(Self::manages(role, user, project))
    }

    pub async fn delete(user: &User, project: &Project) -> laravel::Result<Access> {
        Ok(Role::at_least(project.viewer_role(user).await?, Role::Admin))
    }
}

impl ProjectPolicy {
    /// A denial when the project can't be written to at all, whatever the role.
    fn writable(role: Option<Role>, project: &Project) -> Option<Access> {
        match role {
            None => Some(Access::deny_as_not_found()),
            Some(_) if project.is_archived() => Some(Access::deny("This project is archived.")),
            Some(_) => None,
        }
    }

    fn manages(role: Option<Role>, user: &User, project: &Project) -> Access {
        if role.is_some() && project.is_led_by(user) {
            return Access::allow();
        }

        Role::at_least(role, Role::Admin)
    }
}

#[factory(Project)]
pub struct ProjectFactory;

impl ProjectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Project> {
        let key: String = (0..4).map(|_| char::from(b'A' + fake.number(0..=25_u8))).collect();

        create!(Project {
            organization: Organization::factory(),
            key,
            name: fake.words(2),
            visibility: Visibility::Organization,
        })
    }

    #[must_use]
    pub fn private(self) -> Self {
        self.state(|project, _| project.visibility(Visibility::Private))
    }

    #[must_use]
    pub fn archived(self) -> Self {
        self.state(|project, _| project.archived_at(laravel::now()))
    }
}
