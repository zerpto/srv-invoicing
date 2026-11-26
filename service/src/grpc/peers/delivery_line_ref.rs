use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// What fulfillment says about one delivery line of a sales order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryLineRef {
    pub line_id: Uuid,
    pub delivery_id: Uuid,
    /// Only a line of a posted delivery can be invoiced.
    pub posted: bool,
    /// The sales order line it delivers.
    pub sales_order_line_id: Uuid,
    pub item_id: Option<Uuid>,
    /// Quantity delivered on the line, positive.
    pub quantity: Decimal,
}
