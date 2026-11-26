use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// What fulfillment says about one goods receipt line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiptLineRef {
    pub goods_receipt_id: Uuid,
    /// Only a line of a posted receipt can be billed.
    pub posted: bool,
    pub purchase_order_id: Uuid,
    pub purchase_order_line_id: Uuid,
    pub item_id: Option<Uuid>,
    /// Quantity received on the line.
    pub quantity: Decimal,
}
