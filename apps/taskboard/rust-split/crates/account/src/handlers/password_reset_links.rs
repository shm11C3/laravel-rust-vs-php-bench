use laravel::auth::Passwords;
use laravel::inertia::{self, Page};
use laravel::mail;
use laravel::prelude::*;
use taskboard_core::models::User;
use taskboard_domain::mail::PasswordResetMail;

use crate::handlers::password_resets;

#[laravel::input]
#[validate(anyone)]
pub struct ResetLinkRequest {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

pub async fn create() -> Page {
    inertia::render("Auth/ForgotPassword", ())
}

/// Emails a reset link when the address has an account, and answers the same either way.
pub async fn store(passwords: Passwords<User>, Valid(input): Valid<ResetLinkRequest>) -> laravel::Result<Redirect> {
    let email = &input.email;

    passwords
        .send_reset_link_with(email, async |user, token| {
            let url = route!(password_resets::create, token = &token, email = email)?;

            mail::to(&user).queue(PasswordResetMail::new(&user, url)).await
        })
        .await?;

    Ok(redirect!(create).with(
        "success",
        "If that address has an account, we have emailed a password reset link.",
    ))
}
