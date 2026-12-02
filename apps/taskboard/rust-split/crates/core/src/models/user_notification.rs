use laravel::auth::{Access, policy};
use laravel::db;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Project, Task, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
    TaskAssigned,
    Mentioned,
    Commented,
    DueSoon,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, db::Json)]
pub struct NotificationData {
    pub task_key: String,
    pub task_title: String,
    /// `None` when nobody caused the notification, as with due-date reminders.
    pub actor_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub excerpt: Option<String>,
}

#[model]
pub struct UserNotification {
    pub id: i64,
    pub user_id: i64,
    pub kind: NotificationKind,
    pub task_id: Option<i64>,
    pub data: NotificationData,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub task: BelongsTo<Option<Task>>,
}

impl UserNotification {
    /// Notifies the user about a task. Comment notifications carry an excerpt of the comment.
    pub async fn send(
        user_id: i64,
        kind: NotificationKind,
        task: &Task,
        project: &Project,
        actor: Option<&User>,
        excerpt: Option<String>,
    ) -> laravel::Result<UserNotification> {
        let data = NotificationData {
            task_key: task.key(project),
            task_title: task.title.clone(),
            actor_name: actor.map(|actor| actor.name.clone()),
            excerpt,
        };

        create!(UserNotification {
            user_id,
            kind,
            task,
            data,
        })
        .await
    }

    pub fn is_unread(&self) -> bool {
        self.read_at.is_none()
    }

    /// Marks the notification read, keeping the time it was first read.
    pub async fn mark_read(&mut self) -> laravel::Result<()> {
        if self.is_unread() {
            update!(self {
                read_at: laravel::now()
            })
            .await?;
        }

        Ok(())
    }

    pub async fn mark_unread(&mut self) -> laravel::Result<()> {
        update!(self {
            read_at: None::<Timestamp>
        })
        .await?;

        Ok(())
    }

    pub async fn unread_count(user: &User) -> laravel::Result<u64> {
        UserNotification::query()
            .filter(UserNotification::user_id.eq(user.id) & UserNotification::read_at.is_null())
            .count()
            .await
    }
}

/// Someone else's notifications answer `404`, so nobody learns they exist.
pub struct UserNotificationPolicy;

#[policy]
impl UserNotificationPolicy {
    pub fn update(user: &User, notification: &UserNotification) -> Access {
        if notification.user_id == user.id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(UserNotification)]
pub struct UserNotificationFactory;

impl UserNotificationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<UserNotification> {
        let data = NotificationData {
            task_key: format!("TB-{}", fake.number(1..=999)),
            task_title: fake.sentence(),
            actor_name: Some(fake.name()),
            excerpt: None,
        };

        create!(UserNotification {
            user: User::factory(),
            kind: NotificationKind::TaskAssigned,
            data,
        })
    }

    #[must_use]
    pub fn read(self) -> Self {
        self.state(|notification, _| notification.read_at(laravel::now()))
    }
}
