use loco_rs::app::AppContext;
use serde_json::Value;
use uuid::Uuid;
use zerpto_core::events::{consumer::EventHandler, envelope::EventEnvelope};
use zerpto_invoicing::events::PaymentEventHandler;

/// Hands payment's event to the consumer, as a delivery from its stream does.
pub async fn deliver(ctx: &AppContext, event_type: &str, tenant: Uuid, data: &Value) {
    let event = EventEnvelope::new(event_type, Some(tenant.to_string()), data.clone());
    PaymentEventHandler
        .handle(ctx, event)
        .await
        .expect("the event is applied");
}
