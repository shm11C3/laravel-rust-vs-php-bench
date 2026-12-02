use laravel::auth::{Access, policy};
use laravel::db;
use laravel::model::{BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{AutomationRule, Invitation, Membership, Project, Role, User, Webhook};
use crate::support::plans;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    Free,
    Team,
    Business,
}

impl Plan {
    /// How many unarchived projects the plan allows, or `None` for no limit.
    pub fn projects_limit(self) -> Option<u64> {
        match self {
            Self::Free => Some(3),
            Self::Team => Some(50),
            Self::Business => None,
        }
    }

    /// How many seats the plan allows, memberships and pending invitations together, or `None`
    /// for no limit.
    pub fn members_limit(self) -> Option<u64> {
        match self {
            Self::Free => Some(5),
            Self::Team => Some(50),
            Self::Business => None,
        }
    }
}

/// How much of its plan an organization uses, as `Organizations/Show` reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PlanUsage {
    pub projects: u64,
    pub projects_limit: Option<u64>,
    pub members: u64,
    pub members_limit: Option<u64>,
}

impl PlanUsage {
    /// Whether the organization uses more than its plan allows, as it may after a downgrade.
    pub fn is_over_limit(&self) -> bool {
        plans::exceeds(self.projects_limit, self.projects) || plans::exceeds(self.members_limit, self.members)
    }
}

#[model]
pub struct Organization {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub plan: Plan,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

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
}

impl Organization {
    /// The user's role here, or `None` when they don't belong to the organization.
    pub async fn role_of(&self, user: &User) -> laravel::Result<Option<Role>> {
        Membership::role_in(self.id, user).await
    }

    /// Whether someone with this email address, in any letter case, belongs to the organization.
    pub async fn has_member_with_email(&self, email: &str) -> laravel::Result<bool> {
        let users = User::query()
            .filter(db::Condition::from(db::raw!("lower(email) = lower({email})")))
            .select_column(User::id);

        self.memberships()
            .filter(Membership::user_id.is_in(users))
            .exists()
            .await
    }

    pub async fn active_projects_count(&self) -> laravel::Result<u64> {
        self.projects().filter(Project::archived_at.is_null()).count().await
    }

    /// Memberships plus pending invitations. A pending invitation to `except_email`, the one being
    /// replaced or accepted, is left out: it already holds the seat being asked for.
    pub async fn seats_taken(&self, except_email: Option<&str>) -> laravel::Result<u64> {
        let pending = self
            .invitations()
            .filter(Invitation::accepted_at.is_null() & Invitation::expires_at.is_future())
            .filter(except_email.map(|email| db::Condition::from(db::raw!("lower(email) <> lower({email})"))))
            .count()
            .await?;

        Ok(self.memberships().count().await? + pending)
    }

    pub async fn has_room_for_project(&self) -> laravel::Result<bool> {
        Ok(plans::allows(
            self.plan.projects_limit(),
            self.active_projects_count().await?,
        ))
    }

    pub async fn has_room_for_member(&self, except_email: Option<&str>) -> laravel::Result<bool> {
        Ok(plans::allows(
            self.plan.members_limit(),
            self.seats_taken(except_email).await?,
        ))
    }

    pub async fn usage(&self) -> laravel::Result<PlanUsage> {
        Ok(PlanUsage {
            projects: self.active_projects_count().await?,
            projects_limit: self.plan.projects_limit(),
            members: self.seats_taken(None).await?,
            members_limit: self.plan.members_limit(),
        })
    }
}

/// Every check answers `404` to outsiders so they can't learn the organization exists.
pub struct OrganizationPolicy;

#[policy]
impl OrganizationPolicy {
    pub async fn view(user: &User, organization: &Organization) -> laravel::Result<Access> {
        Ok(Role::at_least(organization.role_of(user).await?, Role::Guest))
    }

    pub async fn create_project(user: &User, organization: &Organization) -> laravel::Result<Access> {
        Ok(Role::at_least(organization.role_of(user).await?, Role::Member))
    }

    pub async fn manage(user: &User, organization: &Organization) -> laravel::Result<Access> {
        Ok(Role::at_least(organization.role_of(user).await?, Role::Admin))
    }

    pub async fn delete(user: &User, organization: &Organization) -> laravel::Result<Access> {
        Ok(Role::at_least(organization.role_of(user).await?, Role::Owner))
    }
}

#[factory(Organization)]
pub struct OrganizationFactory;

impl OrganizationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Organization> {
        create!(Organization {
            name: fake.company(),
            slug: fake.unique().slug(),
            plan: Plan::Free,
        })
    }
}
