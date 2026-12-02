use laravel::auth::{EmailVerification, MustVerifyEmail};
use laravel::prelude::*;

use crate::actions;
use crate::models::User;

/// Sends another verification link, unless the address is already verified.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::back().with("success", "Your email address is already verified."));
    }

    actions::accounts::send_verification_link(&verification, &user).await?;

    Ok(Redirect::back().with(
        "success",
        "A new verification link has been sent to your email address.",
    ))
}
