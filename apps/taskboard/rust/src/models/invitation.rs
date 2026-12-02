use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Organization, Role, User};

#[model]
pub struct Invitation {
    pub id: i64,
    pub organization_id: i64,
    pub email: String,
    pub role: Role,
    #[serde(skip)]
    pub token: String,
    pub invited_by_id: i64,
    pub expires_at: Timestamp,
    pub accepted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to(foreign_key = "invited_by_id")]
    pub inviter: BelongsTo<User>,
}

impl Invitation {
    pub const VALID_FOR_DAYS: i64 = 7;
    pub const TOKEN_LENGTH: usize = 40;

    pub fn new_token() -> String {
        laravel::str::random(Self::TOKEN_LENGTH)
    }

    pub fn is_pending(&self) -> bool {
        self.accepted_at.is_none() && self.expires_at > laravel::now().timestamp()
    }

    /// What the audit log records about the invitation.
    pub fn audit_summary(&self) -> serde_json::Value {
        serde_json::json!({ "email": self.email, "role": self.role })
    }
}

pub struct InvitationPolicy;

#[policy]
impl InvitationPolicy {
    pub fn accept(user: &User) -> Access {
        user.verified_only()
    }
}

#[factory(Invitation)]
pub struct InvitationFactory;

impl InvitationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Invitation> {
        create!(Invitation {
            organization: Organization::factory(),
            email: fake.unique().email(),
            role: Role::Member,
            token: Invitation::new_token(),
            inviter: User::factory(),
            expires_at: laravel::now().plus(Invitation::VALID_FOR_DAYS.days()),
        })
    }

    #[must_use]
    pub fn expired(self) -> Self {
        self.state(|invitation, _| invitation.expires_at(laravel::now().minus(1.day())))
    }

    #[must_use]
    pub fn accepted(self) -> Self {
        self.state(|invitation, _| invitation.accepted_at(laravel::now()))
    }
}
