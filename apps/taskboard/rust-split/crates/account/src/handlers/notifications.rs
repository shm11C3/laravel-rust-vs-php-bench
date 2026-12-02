use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use taskboard_core::models::{Task, User, UserNotification};
use taskboard_http::resources::NotificationEntry;

const PER_PAGE: u64 = 30;

/// The user's notifications: unread ones first, then newest first.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let notifications = UserNotification::query()
        .filter(UserNotification::user_id.eq(user.id))
        .with(UserNotification::task.with(Task::project))
        .order_by(db::raw!("read_at is not null"))
        .order_by(UserNotification::created_at.desc())
        .order_by(UserNotification::id.desc())
        .paginate(PER_PAGE)
        .await?
        .with_query_string()
        .map(NotificationEntry::new);

    Ok(inertia::render("Notifications/Index", props! { notifications }))
}
