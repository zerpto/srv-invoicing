use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// Where a customer invoice line made from a posted delivery comes from: the
/// sales order line (order's) and the delivery line (fulfillment's) it bills.
/// Kept on the line for as long as the line is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliverySource {
    pub sales_order_id: Uuid,
    pub sales_order_line_id: Uuid,
    pub delivery_id: Uuid,
    pub delivery_line_id: Uuid,
    /// The delivery line's quantity when the invoice line was made: the most
    /// the line may bill.
    pub delivered_quantity: Decimal,
}
