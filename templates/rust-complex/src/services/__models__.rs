use std::collections::BTreeMap;

use laravel::http::client;
use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

use crate::models::__Model__;

const QUOTE_URL: &str = "https://pricing.example.test/v1/__models__/quotes";

#[derive(Serialize)]
pub struct QuoteRequest {
    pub reference: String,
    pub title: String,
    pub currency: String,
    pub region: String,
    pub customer: Customer,
    pub lines: Vec<QuoteLine>,
    pub metadata: BTreeMap<String, String>,
}

#[derive(Serialize)]
pub struct Customer {
    pub id: i64,
    pub address: Address,
}

#[derive(Serialize)]
pub struct Address {
    pub line1: String,
    pub line2: Option<String>,
    pub city: String,
    pub postal_code: String,
    pub country: String,
}

#[derive(Serialize, Deserialize)]
pub struct QuoteLine {
    pub sku: String,
    pub description: String,
    pub unit_price: Decimal,
    pub quantity: u32,
}

#[derive(Deserialize)]
pub struct QuoteResponse {
    pub reference: String,
    pub currency: String,
    pub total: Decimal,
    pub lines: Vec<QuoteLine>,
    #[serde(default)]
    pub warnings: Vec<String>,
    pub expires_at: Option<String>,
}

pub async fn fetch_quote(__model__: &__Model__) -> laravel::Result<QuoteResponse> {
    let request = QuoteRequest {
        reference: format!("__model__-{}", __model__.id),
        title: __model__.title.clone(),
        currency: "JPY".into(),
        region: "domestic".into(),
        customer: Customer {
            id: __model__.user_id,
            address: Address {
                line1: "1-1 Chiyoda".into(),
                line2: None,
                city: "Tokyo".into(),
                postal_code: "100-0001".into(),
                country: "JP".into(),
            },
        },
        lines: vec![QuoteLine {
            sku: format!("sku-__model__-{}", __model__.id),
            description: __model__.title.clone(),
            unit_price: Decimal::from(1000),
            quantity: 1,
        }],
        metadata: BTreeMap::from([("source".into(), "app".into())]),
    };

    Ok(client::post(QUOTE_URL).json(&request).await?.json()?)
}
