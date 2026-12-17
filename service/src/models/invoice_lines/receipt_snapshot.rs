use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// What a bill line for a goods receipt line keeps of the receipt and the order.
///
/// Taken when the line is written: enough for the three-way match and the
/// receipts a bill covers, without asking fulfillment or order again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiptSnapshot {
    pub receipt_line_id: Uuid,
    pub goods_receipt_id: Uuid,
    pub purchase_order_id: Uuid,
    pub purchase_order_line_id: Uuid,
    /// Quantity received on the receipt line.
    pub received_quantity: Decimal,
    /// Price of one unit as ordered.
    pub ordered_unit_price: Decimal,
    /// The account the order line is booked to: the line's last fallback.
    pub ordered_account_id: Option<Uuid>,
}

impl ReceiptSnapshot {
    /// Whether a line bills no more than was received, at the ordered price,
    /// as the monolith's `matches`. The tolerances are 0 for now.
    #[must_use]
    pub fn matches(
        quantity: Decimal,
        unit_price: Decimal,
        received: Decimal,
        ordered: Decimal,
    ) -> bool {
        quantity <= received && unit_price == ordered
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_up_to_what_was_received_at_the_ordered_price() {
        let d = |v: i64| Decimal::from(v);
        assert!(ReceiptSnapshot::matches(d(50), d(52000), d(60), d(52000)));
        assert!(ReceiptSnapshot::matches(d(60), d(52000), d(60), d(52000)));
        assert!(!ReceiptSnapshot::matches(d(61), d(52000), d(60), d(52000)));
        assert!(!ReceiptSnapshot::matches(d(60), d(52001), d(60), d(52000)));
    }
}
