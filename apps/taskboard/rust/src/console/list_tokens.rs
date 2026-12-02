use laravel::console::{Console, command};
use laravel::time::Timestamp;

use crate::models::{ApiToken, User};

/// List a user's API tokens, newest first, such as to find out which one leaked.
#[command("tokens:list")]
pub async fn list_tokens(
    /// The email address of the user whose tokens to list.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(user) = User::first_where(User::email.eq(email.to_lowercase())).await? else {
        console.error(format!("There's no user with the email `{email}`."));

        return Ok(1);
    };

    let tokens = user.api_tokens().order_by(ApiToken::id.desc()).get().await?;

    if tokens.is_empty() {
        console.info(format!("{} has no API tokens.", user.email));

        return Ok(0);
    }

    console.table(
        ["ID", "Name", "Abilities", "Last used", "Expires"],
        tokens.iter().map(|token| {
            [
                token.id.to_string(),
                token.name.clone(),
                abilities(token),
                moment(token.last_used_at, "never"),
                if token.is_expired() {
                    format!("expired {}", moment(token.expires_at, ""))
                } else {
                    moment(token.expires_at, "never")
                },
            ]
        }),
    );

    Ok(0)
}

fn abilities(token: &ApiToken) -> String {
    let names: Vec<&str> = token.abilities.iter().map(|ability| ability.name()).collect();

    names.join(", ")
}

fn moment(at: Option<Timestamp>, otherwise: &str) -> String {
    at.map_or_else(
        || otherwise.to_owned(),
        |at| at.strftime("%Y-%m-%d %H:%M UTC").to_string(),
    )
}
