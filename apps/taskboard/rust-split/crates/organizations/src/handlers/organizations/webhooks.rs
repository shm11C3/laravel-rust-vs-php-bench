use laravel::db::{self, Json};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde::Serialize;
use serde_json::json;
use taskboard_core::models::{
    AuditLog, Organization, OrganizationPolicy, User, Webhook, WebhookDelivery, WebhookEvent,
};
use taskboard_core::support::changes::Changes;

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

pub async fn store(organization: Organization, input: ValidRequest<NewWebhook>) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();

    db::transaction(async |_| {
        let webhook = create!(Webhook {
            organization: &organization,
            url: input.url,
            secret: Webhook::new_secret()?,
            events: Json(input.events),
            enabled: input.enabled.unwrap_or(true),
        })
        .await?;

        AuditLog::record(&request, &webhook, "created", json!({ "url": webhook.url })).await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(index, &organization).with("success", "Webhook created."))
}

/// Changes to the URL, events, or `enabled` are audited together, and a new secret separately.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut webhook: Webhook,
    input: ValidRequest<WebhookChanges>,
) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();
    let organization = Organization::find_or_fail(webhook.organization_id).await?;

    user.authorize(OrganizationPolicy::manage, &organization).await?;

    let before = webhook.clone();
    let enabled = input.enabled.unwrap_or(webhook.enabled);

    db::transaction(async |_| {
        update!(webhook {
            url: input.url,
            events: Json(input.events),
            enabled,
        })
        .await?;

        let mut changes = Changes::default();

        changes.record("url", &before.url, &webhook.url)?;
        changes.record("events", &before.events, &webhook.events)?;
        changes.record("enabled", &before.enabled, &webhook.enabled)?;

        if !changes.is_empty() {
            changes.note("url", &webhook.url)?;

            AuditLog::record(&request, &webhook, "updated", changes).await?;
        }

        if input.rotate_secret {
            update!(webhook {
                secret: Webhook::new_secret()?
            })
            .await?;

            AuditLog::record(&request, &webhook, "secret_rotated", json!({ "url": webhook.url })).await?;
        }

        Ok(())
    })
    .await?;

    Ok(redirect!(index, &organization).with("success", "Webhook updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    webhook: Webhook,
    request: Request,
) -> laravel::Result<Redirect> {
    let organization = Organization::find_or_fail(webhook.organization_id).await?;

    user.authorize(OrganizationPolicy::manage, &organization).await?;

    db::transaction(async |_| {
        AuditLog::record(&request, &webhook, "deleted", json!({ "url": webhook.url })).await?;

        webhook.delete().await
    })
    .await?;

    Ok(redirect!(index, &organization).with("success", "Webhook deleted."))
}
