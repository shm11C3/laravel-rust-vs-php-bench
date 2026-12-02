use laravel::db::Json;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Organization, OrganizationPolicy, User, Webhook, WebhookDelivery, WebhookEvent};

#[laravel::input]
#[validate(authorize(OrganizationPolicy::manage, route("organization")))]
pub struct NewWebhook {
    #[validate(required, url("http", "https"), max_length(2000))]
    url: String,
    #[validate(required, distinct)]
    events: Vec<WebhookEvent>,
    enabled: Option<bool>,
}

/// Leaving `enabled` out keeps the webhook's current setting.
#[laravel::input]
#[validate(authenticated)]
pub struct WebhookChanges {
    #[validate(required, url("http", "https"), max_length(2000))]
    url: String,
    #[validate(required, distinct)]
    events: Vec<WebhookEvent>,
    enabled: Option<bool>,
    #[serde(default)]
    rotate_secret: bool,
}

/// A webhook without its secret, with its latest delivery attempts.
#[derive(Serialize)]
struct WebhookRow {
    #[serde(flatten)]
    webhook: Webhook,
    recent_deliveries: Vec<WebhookDelivery>,
}

pub async fn index(Authenticated(user): Authenticated<User>, organization: Organization) -> laravel::Result<Page> {
    user.authorize(OrganizationPolicy::manage, &organization).await?;

    let mut webhooks = Vec::new();

    for webhook in organization.webhooks().order_by(Webhook::id).get().await? {
        let recent_deliveries = webhook
            .deliveries()
            .order_by(WebhookDelivery::attempted_at.desc())
            .order_by(WebhookDelivery::id.desc())
            .limit(Webhook::RECENT_DELIVERIES)
            .get()
            .await?;

        webhooks.push(WebhookRow {
            webhook,
            recent_deliveries,
        });
    }

    Ok(inertia::render("Webhooks/Index", props! { organization, webhooks }))
}

pub async fn store(organization: Organization, Valid(input): Valid<NewWebhook>) -> laravel::Result<Redirect> {
    create!(Webhook {
        organization: &organization,
        url: input.url,
        secret: Webhook::new_secret()?,
        events: Json(input.events),
        enabled: input.enabled.unwrap_or(true),
    })
    .await?;

    Ok(redirect!(index, &organization).with("success", "Webhook created."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut webhook: Webhook,
    Valid(input): Valid<WebhookChanges>,
) -> laravel::Result<Redirect> {
    let organization = Organization::find_or_fail(webhook.organization_id).await?;

    user.authorize(OrganizationPolicy::manage, &organization).await?;

    let enabled = input.enabled.unwrap_or(webhook.enabled);

    update!(webhook {
        url: input.url,
        events: Json(input.events),
        enabled,
    })
    .await?;

    if input.rotate_secret {
        update!(webhook {
            secret: Webhook::new_secret()?
        })
        .await?;
    }

    Ok(redirect!(index, &organization).with("success", "Webhook updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, webhook: Webhook) -> laravel::Result<Redirect> {
    let organization = Organization::find_or_fail(webhook.organization_id).await?;

    user.authorize(OrganizationPolicy::manage, &organization).await?;

    webhook.delete().await?;

    Ok(redirect!(index, &organization).with("success", "Webhook deleted."))
}
