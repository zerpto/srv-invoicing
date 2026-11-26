use sea_orm::prelude::Decimal;
use serde_json::Value;
use uuid::Uuid;

use super::{Allocation, DueChange, Movement};

/// What one payment event says about one invoice or bill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentChange {
    pub tenant_id: Uuid,
    /// The invoice or bill.
    pub document_id: Uuid,
    pub payment_id: Uuid,
    /// The customer who paid, or the vendor paid.
    pub party_id: Uuid,
    pub currency: String,
    pub movement: Movement,
    pub actor_id: Option<Value>,
    /// The event's allocations to this document.
    pub allocations: Vec<Allocation>,
}

impl DocumentChange {
    /// What to tell readers when the amount due went from `before` to
    /// `after`; `None` when it did not move.
    #[must_use]
    pub fn due_change(&self, before: Decimal, after: Decimal) -> Option<DueChange> {
        if before == after {
            return None;
        }
        let cause = if after < before {
            "payment_allocated"
        } else if self.movement == Movement::Voided {
            "payment_voided"
        } else {
            "payment_allocation_removed"
        };
        Some(DueChange {
            cause,
            amount: (after - before).abs(),
            payment_id: self.payment_id,
            allocation_id: match self.allocations.as_slice() {
                [only] => Some(only.id),
                _ => None,
            },
            actor_id: self.actor_id.clone(),
        })
    }
}
