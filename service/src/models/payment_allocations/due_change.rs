use sea_orm::prelude::Decimal;
use serde_json::Value;
use uuid::Uuid;

/// How an invoice's or a bill's amount due moved, as
/// `*.amount_due_changed` tells it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueChange {
    /// `payment_allocated`, `payment_allocation_removed` or `payment_voided`.
    pub cause: &'static str,
    /// How much it moved, above zero.
    pub amount: Decimal,
    pub payment_id: Uuid,
    /// The allocation, when the change is one allocation's.
    pub allocation_id: Option<Uuid>,
    /// The payment event's `actor_id`, `null` included; `None` when it had
    /// none.
    pub actor_id: Option<Value>,
}
