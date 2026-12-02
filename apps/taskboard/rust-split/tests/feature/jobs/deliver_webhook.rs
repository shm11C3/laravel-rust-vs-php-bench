use laravel::http::{Method, client};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;
use taskboard_core::models::{Webhook, WebhookDelivery, WebhookEvent};
use taskboard_core::support::webhooks::signature;
use taskboard_domain::jobs::DeliverWebhook;

const URL: &str = "https://hooks.example.com/taskboard";

async fn webhook() -> laravel::Result<Webhook> {
    create!(Webhook::factory() { url: URL, secret: "s3cret" }).await
}

fn delivery_to(webhook: &Webhook) -> DeliverWebhook {
    DeliverWebhook {
        webhook: webhook.clone(),
        event: WebhookEvent::TaskCreated,
        payload: payload(),
    }
}

fn payload() -> Value {
    json!({
        "event": "task.created",
        "occurred_at": "2026-12-02T08:00:00Z",
        "data": { "id": 7, "key": "WEB-7" },
    })
}

async fn deliveries() -> laravel::Result<Vec<WebhookDelivery>> {
    WebhookDelivery::query().order_by(WebhookDelivery::id).get().await
}

#[laravel::test]
async fn successful_deliveries_are_signed_and_recorded(app: Application) -> laravel::Result<()> {
    let webhook = webhook().await?;
    let http = client::fake().with("hooks.example.com/*", 204);

    app.job(delivery_to(&webhook)).await.assert_succeeded();

    http.assert_sent(|request| {
        request.method() == Method::POST
            && request.url() == URL
            && request.header("x-taskboard-signature") == Some(signature("s3cret", request.body()).as_str())
            && request.header("content-type") == Some("application/json")
            && request.data() == payload()
    });

    let deliveries = deliveries().await?;

    assert_eq!(deliveries.len(), 1);
    assert_eq!(deliveries[0].webhook_id, webhook.id);
    assert_eq!(deliveries[0].event, WebhookEvent::TaskCreated);
    assert_eq!(deliveries[0].payload, payload());
    assert_eq!(deliveries[0].status_code, Some(204));
    assert!(deliveries[0].succeeded);
    assert!(Webhook::find_or_fail(webhook.id).await?.last_delivered_at.is_some());

    Ok(())
}

#[laravel::test]
async fn failed_attempts_are_recorded_and_retried(app: Application) -> laravel::Result<()> {
    let webhook = webhook().await?;
    let _http = client::fake().with("hooks.example.com/*", 500);

    app.job(delivery_to(&webhook)).await.assert_failed();

    let deliveries = deliveries().await?;

    assert_eq!(deliveries.len(), 1);
    assert_eq!(deliveries[0].status_code, Some(500));
    assert!(!deliveries[0].succeeded);
    assert!(Webhook::find_or_fail(webhook.id).await?.last_delivered_at.is_none());

    Ok(())
}

#[laravel::test]
async fn unreachable_receivers_are_recorded_without_a_status(app: Application) -> laravel::Result<()> {
    let webhook = webhook().await?;
    let _http = client::fake().with("hooks.example.com/*", client::failed_connection());

    app.job(delivery_to(&webhook)).attempt(3).await.assert_failed();

    let deliveries = deliveries().await?;

    assert_eq!(deliveries.len(), 1);
    assert_eq!(deliveries[0].status_code, None);
    assert!(!deliveries[0].succeeded);

    Ok(())
}

#[laravel::test]
async fn disabled_webhooks_are_left_alone(app: Application) -> laravel::Result<()> {
    let webhook = create!(Webhook::factory() { url: URL, enabled: false }).await?;
    let http = client::fake();

    app.job(delivery_to(&webhook)).await.assert_succeeded();

    http.assert_nothing_sent();
    assert!(deliveries().await?.is_empty());

    Ok(())
}
