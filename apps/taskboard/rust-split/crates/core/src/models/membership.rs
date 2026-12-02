use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Organization, User};

/// Roles in increasing order of power, so `role >= Role::Admin` reads naturally.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Guest,
    Member,
    Admin,
    Owner,
}

impl Role {
    /// Outsiders get a `404`, members below `minimum` a `403`.
    pub fn at_least(role: Option<Role>, minimum: Role) -> Access {
        match role {
            None => Access::deny_as_not_found(),
            Some(role) if role >= minimum => Access::allow(),
            Some(_) => Access::deny("Your role in this organization doesn't allow this."),
        }
    }
}

#[model]
pub struct Membership {
    pub id: i64,
    pub organization_id: i64,
    pub user_id: i64,
    pub role: Role,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Membership {
    pub async fn role_in(organization_id: i64, user: &User) -> laravel::Result<Option<Role>> {
        Membership::query()
            .filter(Membership::organization_id.eq(organization_id) & Membership::user_id.eq(user.id))
            .value(Membership::role)
            .await
    }

    pub async fn exists_for(organization_id: i64, user_id: i64) -> laravel::Result<bool> {
        Membership::query()
            .filter(Membership::organization_id.eq(organization_id) & Membership::user_id.eq(user_id))
            .exists()
            .await
    }

    /// Whether the user belongs to the organization in a role that can own work, unlike guests.
    pub async fn is_contributor(organization_id: i64, user_id: i64) -> laravel::Result<bool> {
        Membership::query()
            .filter(Membership::organization_id.eq(organization_id) & Membership::user_id.eq(user_id))
            .filter(Membership::role.ne(Role::Guest))
            .exists()
            .await
    }

    pub async fn owners_count(organization_id: i64) -> laravel::Result<u64> {
        Membership::query()
            .filter(Membership::organization_id.eq(organization_id) & Membership::role.eq(Role::Owner))
            .count()
            .await
    }
}

pub struct MembershipPolicy;

#[policy]
impl MembershipPolicy {
    /// Only owners may hand out or take away the owner role.
    pub async fn update(user: &User, membership: &Membership, role: &Role) -> laravel::Result<Access> {
        let actor = Membership::role_in(membership.organization_id, user).await?;
        let access = Role::at_least(actor, Role::Admin);

        if access.allowed() && (membership.role == Role::Owner || *role == Role::Owner) {
            return Ok(Role::at_least(actor, Role::Owner));
        }

        Ok(access)
    }

    pub async fn delete(user: &User, membership: &Membership) -> laravel::Result<Access> {
        let actor = Membership::role_in(membership.organization_id, user).await?;

        if actor.is_some() && membership.user_id == user.id {
            return Ok(Access::allow());
        }

        let minimum = if membership.role == Role::Owner {
            Role::Owner
        } else {
            Role::Admin
        };

        Ok(Role::at_least(actor, minimum))
    }
}

#[factory(Membership)]
pub struct MembershipFactory;

impl MembershipFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Membership> {
        create!(Membership {
            organization: Organization::factory(),
            user: User::factory(),
            role: Role::Member,
        })
    }

    #[must_use]
    pub fn role(self, role: Role) -> Self {
        self.state(move |membership, _| membership.role(role))
    }
}
