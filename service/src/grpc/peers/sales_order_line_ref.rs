use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// What order says about one sales order line: what an invoice line for a
/// delivery of it copies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SalesOrderLineRef {
    pub item_id: Option<Uuid>,
    pub description: String,
    /// Price of one unit before tax, as ordered.
    pub unit_price: Decimal,
    /// The revenue account the line is booked to.
    pub account_id: Uuid,
}
