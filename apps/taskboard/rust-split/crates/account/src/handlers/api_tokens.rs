use laravel::db::Json;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use taskboard_core::models::{Ability, ApiToken, ApiTokenPolicy, User};
use taskboard_core::support::tokens;
use taskboard_http::rules::DistinctItem;

#[laravel::input]
#[validate(authenticated)]
pub struct NewToken {
    #[validate(required, max_length(50))]
    name: String,
    #[validate(required, min_items(1), each(DistinctItem))]
    abilities: Vec<Ability>,
    #[validate(min_value(1), max_value(365))]
    expires_in_days: Option<i64>,
}

/// A token as the settings page lists it. The hash never leaves the database.
#[derive(Serialize)]
struct TokenRow {
    id: i64,
    name: String,
    abilities: Vec<Ability>,
    last_used_at: Option<Timestamp>,
    expires_at: Option<Timestamp>,
    created_at: Timestamp,
}

/// The user's tokens, newest first, expired ones included.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tokens: Vec<TokenRow> = user
        .api_tokens()
        .order_by(ApiToken::id.desc())
        .get()
        .await?
        .into_iter()
        .map(|token| TokenRow {
            id: token.id,
            name: token.name,
            abilities: token.abilities.0,
            last_used_at: token.last_used_at,
            expires_at: token.expires_at,
            created_at: token.created_at,
        })
        .collect();

    Ok(inertia::render("Tokens/Index", props! { tokens }))
}

/// Issues a token and flashes its plain text once. Only its hash is stored.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewToken>,
) -> laravel::Result<Redirect> {
    let plain_text = tokens::generate();
    let expires_at = tokens::expires_at(laravel::now().timestamp(), input.expires_in_days);

    create!(ApiToken {
        user: &user,
        name: input.name,
        token_hash: tokens::hash(&plain_text),
        abilities: Json(input.abilities),
        expires_at,
    })
    .await?;

    Ok(redirect!(index)
        .with("success", "Token created. Copy it now; it won't be shown again.")
        .with("token", plain_text))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, api_token: ApiToken) -> laravel::Result<Redirect> {
    user.authorize(ApiTokenPolicy::delete, &api_token).await?;

    api_token.delete().await?;

    Ok(redirect!(index).with("success", "Token revoked."))
}
