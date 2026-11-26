use chrono::NaiveDate;
use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// What a bill being posted takes of its vendor's down payments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownPaymentRequest<'a> {
    pub tenant_id: Uuid,
    pub ap_invoice_id: Uuid,
    pub vendor_id: Uuid,
    pub purchase_order_ids: &'a [Uuid],
    /// What the bill owes, above zero.
    pub amount: Decimal,
    pub currency: &'a str,
    /// The bill's invoice date.
    pub date: NaiveDate,
}
