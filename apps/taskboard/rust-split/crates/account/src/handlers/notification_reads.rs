use laravel::model::update;
use laravel::prelude::*;
use taskboard_core::models::{User, UserNotification, UserNotificationPolicy};

use crate::handlers::notifications;

#[laravel::input]
#[validate(authenticated)]
pub struct NotificationRead {
    notification_id: Option<i64>,
}

/// Marks one notification read, or every unread one when none is named.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NotificationRead>,
) -> laravel::Result<Redirect> {
    let Some(id) = input.notification_id else {
        update!(UserNotification::query()
            .filter(UserNotification::user_id.eq(user.id) & UserNotification::read_at.is_null())
        {
            read_at: laravel::now()
        })
        .await?;

        return Ok(redirect!(notifications::index).with("success", "All notifications marked as read."));
    };

    let mut notification = UserNotification::find_or_fail(id).await?;

    user.authorize(UserNotificationPolicy::update, &notification).await?;

    notification.mark_read().await?;

    Ok(redirect!(notifications::index).with("success", "Notification marked as read."))
}

/// Marks a notification unread again.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut user_notification: UserNotification,
) -> laravel::Result<Redirect> {
    user.authorize(UserNotificationPolicy::update, &user_notification)
        .await?;

    user_notification.mark_unread().await?;

    Ok(redirect!(notifications::index).with("success", "Notification marked as unread."))
}
