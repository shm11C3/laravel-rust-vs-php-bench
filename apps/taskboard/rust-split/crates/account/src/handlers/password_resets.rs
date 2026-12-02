use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use taskboard_core::models::User;

use crate::handlers::sessions;

#[laravel::input]
#[validate(anyone)]
pub struct NewPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::auth::page(reset_password)]
pub async fn create(Params(token): Params<String>, Query(link): Query<ResetLink>) -> Page {
    inertia::render("Auth/ResetPassword", props! { token, email => link.email })
}

/// Sets the new password if the link's token is still good, and signs the user out everywhere.
pub async fn store(passwords: Passwords<User>, Valid(input): Valid<NewPassword>) -> laravel::Result<Redirect> {
    passwords.reset(&input.email, &input.token, &input.password).await?;

    Ok(redirect!(sessions::create).with("success", "Your password has been reset."))
}
