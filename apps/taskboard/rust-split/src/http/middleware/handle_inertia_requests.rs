use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;
use taskboard_core::models::{User, UserNotification};
use taskboard_http::resources::UserProfile;

pub struct HandleInertiaRequests;

#[derive(Serialize)]
struct Flash {
    success: Option<String>,
    /// A new API token's plain text, shown once right after it's created.
    token: Option<String>,
}

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        let unread_notifications = match &user {
            Some(user) => UserNotification::unread_count(user).await?,
            None => 0,
        };

        let session = request.session().ok();
        let flash = Flash {
            success: session.as_ref().and_then(|session| session.get::<String>("success")),
            token: session.as_ref().and_then(|session| session.get::<String>("token")),
        };

        let user = user.as_ref().map(UserProfile::from);

        Ok(props! {
            auth => serde_json::json!({ "user": user }),
            flash,
            unread_notifications,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
