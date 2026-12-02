pub mod password;

use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::tz;
use laravel::validation::invalid;
use taskboard_core::models::User;
use taskboard_domain::actions;
use taskboard_http::resources::UserProfile;

use crate::handlers::sessions;

#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct ProfileChanges {
    #[validate(required, max_length(100))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
    #[validate(required, timezone)]
    timezone: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AccountDeletion {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> Page {
    let mut timezones: Vec<String> = tz::db().available().map(|name| name.to_string()).collect();

    timezones.sort_unstable();
    timezones.dedup();

    let user = UserProfile::from(&user);

    inertia::render("Profile/Edit", props! { user, timezones })
}

/// A new email address has to be verified again, so it's sent a link.
pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(input): Valid<ProfileChanges>,
) -> laravel::Result<Redirect> {
    let email_changed = input.email != user.email;
    let email_verified_at = if email_changed { None } else { user.email_verified_at };

    update!(user {
        email_verified_at,
        ..input
    })
    .await?;

    if email_changed {
        actions::accounts::send_verification_link(&verification, &user).await?;
    }

    Ok(redirect!(edit).with("success", "Profile updated."))
}

/// Deletes the account once the password checks out. The only owner of an organization has to
/// hand it over first.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    Valid(_): Valid<AccountDeletion>,
) -> laravel::Result<Redirect> {
    if user.is_sole_owner().await? {
        invalid!(account => "Transfer ownership of your organizations before deleting your account.");
    }

    auth.logout().await?;

    Box::pin(actions::accounts::delete(user)).await?;

    Ok(redirect!(sessions::create).with("success", "Your account has been deleted."))
}
