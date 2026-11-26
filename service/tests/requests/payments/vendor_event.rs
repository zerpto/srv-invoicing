use serde_json::{json, Value};
use uuid::Uuid;

use crate::requests::support::Fixture;

/// The `data` of a `vendor_payment.*` event of `payment` naming one
/// allocation of `amount` to `bill` (both plain ids).
pub fn vendor_event(
    tenant: Uuid,
    payment: Uuid,
    allocation: Uuid,
    bill: &str,
    amount: &str,
) -> Value {
    json!({
        "tenant_id": tenant,
        "payment_id": payment,
        "vendor_id": Fixture::Vendor.wire(),
        "currency": "IDR",
        "allocations": [{"invoice_id": bill, "amount": amount, "allocation_id": allocation}],
    })
}
