use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use taskboard_core::models::User;

use crate::handlers::profile;

#[laravel::input]
#[validate(authenticated)]
pub struct PasswordChange {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// Changes the password, which signs the user out everywhere but here.
pub async fn update(auth: Auth<User>, Valid(input): Valid<PasswordChange>) -> laravel::Result<Redirect> {
    auth.update_password(&input.password).await?;

    Ok(redirect!(profile::edit).with("success", "Password updated."))
}
