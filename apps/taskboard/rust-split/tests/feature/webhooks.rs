use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;
use taskboard_core::models::{Role, Webhook, WebhookDelivery, WebhookEvent};

use crate::support::{InertiaVisit, organization_with, outsider};

fn webhook_body() -> Value {
    json!({ "url": "https://hooks.example.com/in", "events": ["task.created", "comment.posted"], "enabled": true })
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let webhook = Webhook::factory().create().await?;

    app.get(format!("/organizations/{}/webhooks", webhook.organization_id))
        .await
        .assert_redirect_to("/login");
    app.post(format!("/organizations/{}/webhooks", webhook.organization_id))
        .inertia(webhook_body())
        .await
        .assert_redirect_to("/login");
    app.put(format!("/webhooks/{}", webhook.id))
        .inertia(webhook_body())
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/webhooks/{}", webhook.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn only_admins_manage_webhooks(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let webhook = create!(Webhook::factory() { organization: &organization }).await?;
    let stranger = outsider().await?;

    app.get(format!("/organizations/{}/webhooks", organization.id))
        .acting_as(&member)
        .await
        .assert_forbidden();
    app.post(format!("/organizations/{}/webhooks", organization.id))
        .acting_as(&member)
        .inertia(webhook_body())
        .await
        .assert_forbidden();
    app.put(format!("/webhooks/{}", webhook.id))
        .acting_as(&member)
        .inertia(webhook_body())
        .await
        .assert_forbidden();
    app.post(format!("/organizations/{}/webhooks", organization.id))
        .acting_as(&stranger)
        .inertia(webhook_body())
        .await
        .assert_not_found();
    app.delete(format!("/webhooks/{}", webhook.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    assert_eq!(Webhook::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_page_lists_webhooks_with_recent_deliveries_and_no_secret(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let webhook = create!(Webhook::factory() { organization: &organization }).await?;
    Webhook::factory().create().await?;

    for minutes in 0..7 {
        create!(WebhookDelivery::factory() {
            webhook: &webhook,
            attempted_at: laravel::now().minus(minutes.minutes()),
        })
        .await?;
    }

    let latest = WebhookDelivery::query()
        .order_by(WebhookDelivery::attempted_at.desc())
        .first_or_fail()
        .await?;

    app.get(format!("/organizations/{}/webhooks", organization.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Webhooks/Index")
        .equals("organization.id", organization.id)
        .has_count("webhooks", 1)
        .equals("webhooks.0.id", webhook.id)
        .equals("webhooks.0.events", json!(["task.created"]))
        .missing("webhooks.0.secret")
        .has_count("webhooks.0.recent_deliveries", 5)
        .equals("webhooks.0.recent_deliveries.0.id", latest.id);

    Ok(())
}

#[laravel::test]
async fn admins_can_add_webhooks_with_a_fresh_secret(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;

    app.post(format!("/organizations/{}/webhooks", organization.id))
        .acting_as(&admin)
        .inertia(webhook_body())
        .await
        .assert_redirect_to(format!("/organizations/{}/webhooks", organization.id));

    let webhook = Webhook::query().first_or_fail().await?;

    assert_eq!(webhook.organization_id, organization.id);
    assert_eq!(webhook.url, "https://hooks.example.com/in");
    assert_eq!(
        *webhook.events,
        [WebhookEvent::TaskCreated, WebhookEvent::CommentPosted]
    );
    assert!(webhook.enabled);
    assert_eq!(webhook.secret.len(), 64);
    assert!(webhook.secret.chars().all(|c| c.is_ascii_hexdigit()));

    Ok(())
}

#[laravel::test]
async fn webhooks_are_validated(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let url = format!("/organizations/{}/webhooks", organization.id);

    for (body, field) in [
        (json!({ "url": "", "events": ["task.created"] }), "url"),
        (
            json!({ "url": "ftp://hooks.example.com", "events": ["task.created"] }),
            "url",
        ),
        (
            json!({ "url": format!("https://example.com/{}", "a".repeat(2000)), "events": ["task.created"] }),
            "url",
        ),
        (json!({ "url": "https://hooks.example.com", "events": [] }), "events"),
        (
            json!({ "url": "https://hooks.example.com", "events": ["task.deleted"] }),
            "events.0",
        ),
    ] {
        app.post(&url)
            .acting_as(&admin)
            .from(&url)
            .inertia(body)
            .await
            .assert_redirect_back()
            .assert_invalid(&[field]);
    }

    assert_eq!(Webhook::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn admins_can_update_webhooks_and_rotate_secrets(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let webhook = create!(Webhook::factory() { organization: &organization }).await?;

    app.put(format!("/webhooks/{}", webhook.id))
        .acting_as(&admin)
        .inertia(json!({ "url": "https://new.example.com", "events": ["member.joined"], "enabled": false }))
        .await
        .assert_redirect_to(format!("/organizations/{}/webhooks", organization.id));

    let updated = Webhook::find_or_fail(webhook.id).await?;

    assert_eq!(updated.url, "https://new.example.com");
    assert_eq!(*updated.events, [WebhookEvent::MemberJoined]);
    assert!(!updated.enabled);
    assert_eq!(updated.secret, webhook.secret);

    app.put(format!("/webhooks/{}", webhook.id))
        .acting_as(&admin)
        .inertia(json!({ "url": "https://new.example.com", "events": ["member.joined"], "rotate_secret": true }))
        .await
        .assert_redirect();

    let rotated = Webhook::find_or_fail(webhook.id).await?;

    assert_ne!(rotated.secret, webhook.secret);
    assert_eq!(rotated.secret.len(), 64);
    assert!(!rotated.enabled);

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_webhooks(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let webhook = create!(Webhook::factory() { organization: &organization }).await?;

    app.delete(format!("/webhooks/{}", webhook.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/organizations/{}/webhooks", organization.id));

    app.assert_model_missing(&webhook).await;

    Ok(())
}
