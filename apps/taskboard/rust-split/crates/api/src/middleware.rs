use laravel::auth::{Authenticate, RequestGuard};
use laravel::container::singleton;
use laravel::http::middleware::Throttle;
use laravel::http::{Next, middleware};
use laravel::model::update;
use laravel::prelude::*;
use taskboard_core::models::{Ability, ApiToken, User};

/// How many requests a token may make per minute.
const REQUESTS_PER_MINUTE: u32 = 60;

/// The token an API request authenticated with, for the middleware and handlers after it.
#[derive(Clone, Debug)]
pub struct CurrentToken(pub ApiToken);

/// Authenticates API requests as the owner of the token that [`authenticate_token`] found.
#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        match request.extension::<CurrentToken>() {
            Some(CurrentToken(token)) => User::find(token.user_id).await,
            None => Ok(None),
        }
    }
}

/// Lets through requests that carry a usable bearer token, answering `401` to the rest, and
/// stamps the token's `last_used_at` whenever the response is a success.
#[middleware]
pub async fn authenticate_token(mut request: Request, next: Next) -> laravel::Result<Response> {
    let token = match request.bearer_token() {
        Some(plain_text) => ApiToken::find_usable(plain_text).await?,
        None => None,
    };
    let token_id = token.as_ref().map(|token| token.id);

    if let Some(token) = token {
        request.extensions_mut().insert(CurrentToken(token));
    }

    let response = Authenticate::via::<ApiTokens>().handle(request, next).await?;

    if let Some(token_id) = token_id
        && response.status().is_success()
    {
        update!(ApiToken::query().filter(ApiToken::id.eq(token_id)) {
            last_used_at: laravel::now()
        })
        .await?;
    }

    Ok(response)
}

/// Allows each token 60 requests a minute. Requests refused for want of a token aren't counted.
#[middleware]
pub async fn throttle_token(request: Request, next: Next) -> laravel::Result<Response> {
    let throttle = Throttle::per_minute(REQUESTS_PER_MINUTE).bucket("api");

    let throttle = match request.extension::<CurrentToken>() {
        Some(CurrentToken(token)) => throttle.by(format!("api-token:{}", token.id)),
        None => throttle,
    };

    throttle.handle(request, next).await
}

/// Refuses, with a `403`, requests whose token lacks `ability`. It runs before the route's
/// records are looked up, so a missing record behind a forbidden route still answers `403`.
#[middleware]
pub async fn require_ability(request: Request, next: Next, ability: Ability) -> laravel::Result<Response> {
    let allowed = request
        .extension::<CurrentToken>()
        .is_some_and(|CurrentToken(token)| token.allows(ability));

    if !allowed {
        laravel::abort!(403, "This token does not have the {} ability.", ability.name());
    }

    Ok(next.run(request).await)
}
