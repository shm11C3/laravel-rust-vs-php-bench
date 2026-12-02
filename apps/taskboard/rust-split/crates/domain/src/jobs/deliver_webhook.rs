use laravel::http::client;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use taskboard_core::models::{Webhook, WebhookDelivery, WebhookEvent};
use taskboard_core::support::webhooks::{SIGNATURE_HEADER, signature};

/// A delivery attempt that didn't get a `2xx` answer, so the queue tries again.
#[derive(Debug, thiserror::Error)]
#[error("delivering an event to webhook {webhook_id} failed ({outcome})")]
pub struct DeliveryFailed {
    pub webhook_id: i64,
    pub outcome: String,
}

/// POSTs a signed event payload to a webhook and records every attempt.
#[derive(Queueable)]
pub struct DeliverWebhook {
    pub webhook: Webhook,
    pub event: WebhookEvent,
    pub payload: serde_json::Value,
}

#[job(tries = 3, backoff = [10.seconds(), 1.minutes()])]
impl DeliverWebhook {
    async fn handle(self) -> laravel::Result<()> {
        let mut webhook = self.webhook;

        if !webhook.enabled {
            return Ok(());
        }

        let body = serde_json::to_vec(&self.payload)?;
        let response = client::post(&webhook.url)
            .timeout(10.seconds())
            .header(SIGNATURE_HEADER, signature(&webhook.secret, &body))
            .body(body, "application/json")
            .await;

        let status_code = response
            .as_ref()
            .ok()
            .map(|response| i32::from(response.status().as_u16()));
        let succeeded = response.as_ref().is_ok_and(client::Response::successful);

        create!(WebhookDelivery {
            webhook: &webhook,
            event: self.event,
            payload: self.payload,
            status_code,
            attempted_at: laravel::now(),
            succeeded,
        })
        .await?;

        if !succeeded {
            let outcome = match &response {
                Ok(response) => format!("status {}", response.status()),
                Err(error) => error.to_string(),
            };

            return Err(DeliveryFailed {
                webhook_id: webhook.id,
                outcome,
            }
            .into());
        }

        update!(webhook {
            last_delivered_at: laravel::now()
        })
        .await?;

        Ok(())
    }
}
