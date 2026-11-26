use std::collections::HashMap;

use uuid::Uuid;

use super::SalesOrderLineRef;

/// What order says about one sales order, enough to invoice its deliveries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SalesOrderRef {
    pub sales_order_id: Uuid,
    /// Document number, for example `SO-2026-00042`.
    pub number: String,
    /// Whether an invoice can be made from it: confirmed, partially
    /// delivered, delivered or invoiced. Not a draft and not cancelled.
    pub invoiceable: bool,
    pub customer_id: Uuid,
    /// ISO 4217 code of the order's amounts.
    pub currency: String,
    /// The order's lines, by line id.
    pub lines: HashMap<Uuid, SalesOrderLineRef>,
}
