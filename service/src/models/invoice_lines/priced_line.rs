use sea_orm::prelude::Decimal;
use uuid::Uuid;

use super::{DeliverySource, ReceiptSnapshot};

/// A checked line with its amounts.
#[derive(Debug, Clone)]
pub struct PricedLine {
    /// Customer invoices only: the id of a stored line a change keeps. `None`
    /// for a new line, which gets a new id.
    pub id: Option<Uuid>,
    pub item_id: Option<Uuid>,
    pub account_id: Uuid,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub subtotal: Decimal,
    pub tax: Decimal,
    /// Bills only: the receipt line billed, as fulfillment and order told it.
    pub receipt: Option<ReceiptSnapshot>,
    /// Customer invoices only: the delivery line billed, for a line made from
    /// a sales order's posted delivery.
    pub delivery: Option<DeliverySource>,
}
