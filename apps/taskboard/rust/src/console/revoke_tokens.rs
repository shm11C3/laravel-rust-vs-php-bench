use laravel::console::{Console, command};

use crate::models::{ApiToken, User};

/// Revoke every API token of a user, such as when one has leaked or the person has left.
#[command("tokens:revoke")]
pub async fn revoke_tokens(
    /// The email address of the user whose tokens to revoke.
    email: String,
    /// Revoke without asking first.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(user) = User::first_where(User::email.eq(email.to_lowercase())).await? else {
        console.error(format!("There's no user with the email `{email}`."));

        return Ok(1);
    };

    let tokens = user.api_tokens().count().await?;

    if tokens == 0 {
        console.info(format!("{} has no API tokens.", user.email));

        return Ok(0);
    }

    if !force
        && !console
            .confirm(format!("Revoke {tokens} API tokens of {}?", user.email))
            .default(false)
            .await?
    {
        return Ok(0);
    }

    let revoked = ApiToken::query().filter(ApiToken::user_id.eq(user.id)).delete().await?;

    console.success(format!("Revoked {revoked} API tokens of {}.", user.email));

    Ok(0)
}
