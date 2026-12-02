use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::model::create;
use laravel::prelude::*;
use taskboard_core::models::User;
use taskboard_domain::actions;

use crate::handlers::dashboard;

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
    #[validate(timezone)]
    timezone: Option<String>,
}

pub async fn create() -> Page {
    inertia::render("Auth/Register", ())
}

pub async fn store(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<Registration>,
) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
        timezone: form.timezone.as_deref().unwrap_or("UTC"),
    })
    .await?;

    auth.login(&user).await?;

    actions::accounts::send_verification_link(&verification, &user).await?;

    Ok(redirect!(dashboard::show))
}
