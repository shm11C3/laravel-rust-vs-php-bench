use laravel::auth::EmailVerification;
use laravel::prelude::*;
use taskboard_core::models::User;

use crate::handlers::dashboard;

/// The link in a verification email. An expired, altered, or someone else's link answers `403`.
#[laravel::auth::page(verify_email)]
pub async fn show(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.verify().await?;

    Ok(redirect!(dashboard::show).with("success", "Your email address is verified."))
}
