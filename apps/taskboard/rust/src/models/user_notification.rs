use laravel::db;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Task, User};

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
    pub actor_name: String,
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
    pub async fn unread_count(user: &User) -> laravel::Result<u64> {
        UserNotification::query()
            .filter(UserNotification::user_id.eq(user.id) & UserNotification::read_at.is_null())
            .count()
            .await
    }
}

#[factory(UserNotification)]
pub struct UserNotificationFactory;

impl UserNotificationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<UserNotification> {
        let data = NotificationData {
            task_key: format!("TB-{}", fake.number(1..=999)),
            task_title: fake.sentence(),
            actor_name: fake.name(),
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
