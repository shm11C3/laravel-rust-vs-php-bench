use laravel::auth::{Access, policy};
use laravel::model::{BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{AutomationRule, Invitation, Membership, Project, Role, User, Webhook};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    Free,
    Team,
    Business,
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
