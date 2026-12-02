use std::collections::HashMap;

use laravel::auth::{Access, Authenticatable, MustVerifyEmail, RememberToken};
use laravel::db::Builder;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{ApiToken, Membership, Role, Task, UserNotification};

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub timezone: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub memberships: HasMany<Membership>,
    #[has_many(foreign_key = "assignee_id")]
    pub assigned_tasks: HasMany<Task>,
    #[has_many]
    pub notifications: HasMany<UserNotification>,
    #[has_many]
    pub api_tokens: HasMany<ApiToken>,
}

impl User {
    /// Allows the user once they've verified their email address, as starting or joining an
    /// organization requires.
    pub fn verified_only(&self) -> Access {
        if self.has_verified_email() {
            Access::allow()
        } else {
            Access::deny("Verify your email address first.")
        }
    }

    /// Whether an organization has the user as its only owner, so it would be left without one.
    pub async fn is_sole_owner(&self) -> laravel::Result<bool> {
        let owned = self
            .memberships()
            .filter(Membership::role.eq(Role::Owner))
            .pluck(Membership::organization_id)
            .await?;

        for organization_id in owned {
            if Membership::owners_count(organization_id).await? == 1 {
                return Ok(true);
            }
        }

        Ok(false)
    }

    /// Today's date where the user lives, or in UTC when their timezone isn't recognized.
    pub fn today(&self) -> Date {
        laravel::now()
            .in_tz(&self.timezone)
            .map_or_else(|_| laravel::time::today(), |now| now.date())
    }

    /// The date an instant falls on where the user lives, or in UTC when their timezone isn't
    /// recognized.
    pub fn local_date(&self, at: Timestamp) -> Date {
        at.in_tz(&self.timezone)
            .or_else(|_| at.in_tz("UTC"))
            .map_or_else(|_| laravel::time::today(), |zoned| zoned.date())
    }
}

/// The `{id, name}` shape pages use whenever they show a person.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UserRef {
    pub id: i64,
    pub name: String,
}

impl From<&User> for UserRef {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
        }
    }
}

impl UserRef {
    /// The organization's members, by name.
    pub async fn members_of(organization_id: i64) -> laravel::Result<Vec<UserRef>> {
        let members = Membership::query()
            .filter(Membership::organization_id.eq(organization_id))
            .select_column(Membership::user_id);

        Self::all_of(User::query().filter(User::id.is_in(members))).await
    }

    /// Runs a user query and returns its users by name.
    pub async fn all_of(users: Builder<User>) -> laravel::Result<Vec<UserRef>> {
        let users = users.order_by(User::name).order_by(User::id).get().await?;

        Ok(users.iter().map(UserRef::from).collect())
    }

    /// Looks up several users at once, keyed by ID.
    pub async fn find_many(ids: impl IntoIterator<Item = i64>) -> laravel::Result<HashMap<i64, UserRef>> {
        let ids: Vec<i64> = ids.into_iter().collect();

        if ids.is_empty() {
            return Ok(HashMap::new());
        }

        let users = User::find_many(ids).await?;

        Ok(users.iter().map(|user| (user.id, UserRef::from(user))).collect())
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    #[must_use]
    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
