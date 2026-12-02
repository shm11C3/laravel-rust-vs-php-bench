use laravel::console::{Console, command};
use laravel::prelude::*;

use crate::models::ApiToken;

/// Delete API tokens that expired more than the given number of hours ago.
#[command("tokens:prune")]
pub async fn prune_tokens(
    /// How long, in hours, an expired token is kept so its owner can still see it in the list.
    #[arg(long, default_value_t = 24)]
    hours: i64,
    console: &mut Console,
) -> laravel::Result<()> {
    let cutoff = laravel::now().minus(hours.hours()).timestamp();

    let deleted = ApiToken::query()
        .filter(ApiToken::expires_at.lt(cutoff))
        .delete()
        .await?;

    console.success(format!("Pruned {deleted} expired API tokens."));

    Ok(())
}
