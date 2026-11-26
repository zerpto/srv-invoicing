use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// What order says about one purchase order line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderLineRef {
    pub purchase_order_id: Uuid,
    /// The vendor of the order.
    pub vendor_id: Uuid,
    /// Price of one unit as ordered; a bill line must bill at it.
    pub unit_price: Decimal,
    /// The account the line is booked to; a bill line falls back to it.
    /// `None` when order sends none.
    pub account_id: Option<Uuid>,
}
