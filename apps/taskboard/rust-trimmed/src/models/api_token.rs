use laravel::auth::{Access, policy};
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::support::tokens;

/// What a personal access token lets its holder do through the JSON API.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Ability {
    Read,
    Write,
}

impl Ability {
    pub fn name(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
        }
    }
}

/// A personal access token for the JSON API. Only the SHA-256 of the plain text is stored; the
/// plain text is shown once, right after the token is created.
#[model]
pub struct ApiToken {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub abilities: Json<Vec<Ability>>,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl ApiToken {
    /// The unexpired token with this plain text, if any.
    pub async fn find_usable(plain_text: &str) -> laravel::Result<Option<ApiToken>> {
        let token = ApiToken::first_where(ApiToken::token_hash.eq(tokens::hash(plain_text))).await?;

        Ok(token.filter(|token| !token.is_expired()))
    }

    pub fn allows(&self, ability: Ability) -> bool {
        self.abilities.contains(&ability)
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at
            .is_some_and(|expires_at| expires_at < laravel::now().timestamp())
    }
}

/// Someone else's token answers `404`, so tokens can't be probed by ID.
pub struct ApiTokenPolicy;

#[policy]
impl ApiTokenPolicy {
    pub async fn delete(user: &User, token: &ApiToken) -> laravel::Result<Access> {
        Ok(if token.user_id == user.id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        })
    }
}

#[factory(ApiToken)]
pub struct ApiTokenFactory;

impl ApiTokenFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ApiToken> {
        create!(ApiToken {
            user: User::factory(),
            name: fake.word(),
            token_hash: tokens::hash(&tokens::generate()),
            abilities: Json(vec![Ability::Read, Ability::Write]),
        })
    }

    /// A token whose plain text is `plain_text`, for sending as a bearer token.
    #[must_use]
    pub fn plain_text(self, plain_text: &str) -> Self {
        let hash = tokens::hash(plain_text);

        self.state(move |token, _| token.token_hash(hash.clone()))
    }

    #[must_use]
    pub fn abilities(self, abilities: &[Ability]) -> Self {
        let abilities = abilities.to_vec();

        self.state(move |token, _| token.abilities(Json(abilities.clone())))
    }

    #[must_use]
    pub fn expired(self) -> Self {
        self.state(|token, _| token.expires_at(laravel::now().minus(1.minute())))
    }
}
