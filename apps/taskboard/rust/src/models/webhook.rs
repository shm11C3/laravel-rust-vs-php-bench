use laravel::db::{Builder, Json};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Organization;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum WebhookEvent {
    #[serde(rename = "task.created")]
    TaskCreated,
    #[serde(rename = "task.updated")]
    TaskUpdated,
    #[serde(rename = "task.moved")]
    TaskMoved,
    #[serde(rename = "task.assigned")]
    TaskAssigned,
    #[serde(rename = "task.completed")]
    TaskCompleted,
    #[serde(rename = "comment.posted")]
    CommentPosted,
    #[serde(rename = "attachment.uploaded")]
    AttachmentUploaded,
    #[serde(rename = "member.joined")]
    MemberJoined,
}

#[model]
pub struct Webhook {
    pub id: i64,
    pub organization_id: i64,
    pub url: String,
    #[serde(skip)]
    pub secret: String,
    pub events: Json<Vec<WebhookEvent>>,
    #[default]
    pub enabled: bool,
    pub last_delivered_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[has_many]
    pub deliveries: HasMany<WebhookDelivery>,
}

impl Webhook {
    pub const RECENT_DELIVERIES: u64 = 5;

    /// A random 32-byte signing secret, written as hex.
    pub fn new_secret() -> laravel::Result<String> {
        let mut bytes = [0; 32];

        getrandom::fill(&mut bytes)?;

        Ok(hex::encode(bytes))
    }

    /// The organization's enabled webhooks that subscribe to `event`.
    pub fn subscribed_to(organization_id: i64, event: WebhookEvent) -> Builder<Webhook> {
        Webhook::query()
            .filter(Webhook::organization_id.eq(organization_id) & Webhook::enabled.eq(true))
            .filter(Webhook::events.json_contains(event))
            .order_by(Webhook::id)
    }
}

#[model]
pub struct WebhookDelivery {
    pub id: i64,
    pub webhook_id: i64,
    pub event: WebhookEvent,
    pub payload: serde_json::Value,
    pub status_code: Option<i32>,
    pub attempted_at: Timestamp,
    pub succeeded: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub webhook: BelongsTo<Webhook>,
}

#[factory(Webhook)]
pub struct WebhookFactory;

impl WebhookFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Webhook> {
        create!(Webhook {
            organization: Organization::factory(),
            url: fake.url(),
            secret: laravel::str::random(64),
            events: Json(vec![WebhookEvent::TaskCreated]),
        })
    }
}

#[factory(WebhookDelivery)]
pub struct WebhookDeliveryFactory;

impl WebhookDeliveryFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<WebhookDelivery> {
        create!(WebhookDelivery {
            webhook: Webhook::factory(),
            event: WebhookEvent::TaskCreated,
            payload: serde_json::json!({}),
            status_code: 200,
            attempted_at: laravel::now(),
            succeeded: true,
        })
    }
}
