use serde_json::{Map, Value};
use zerpto_core::helpers::format_amount;

use crate::models::payment_allocations::DueChange;

/// Adds what moved the amount due to the `data` of an
/// `*.amount_due_changed` event.
pub(super) fn amount_due_fields(data: &mut Map<String, Value>, change: &DueChange) {
    data.insert("cause".to_string(), Value::from(change.cause));
    data.insert(
        "amount".to_string(),
        Value::from(format_amount(&change.amount)),
    );
    data.insert(
        "payment_id".to_string(),
        Value::from(change.payment_id.hyphenated().to_string()),
    );
    data.insert(
        "allocation_id".to_string(),
        change
            .allocation_id
            .map_or(Value::Null, |id| Value::from(id.hyphenated().to_string())),
    );
    if let Some(actor) = &change.actor_id {
        data.insert("actor_id".to_string(), actor.clone());
    }
}
