use serde::Deserialize;

use super::payment_line::PaymentLine;

/// What this service reads of the `data` of payment's events
/// (`contract.event/events/payment/`). A tolerant reader: every field is
/// optional and unknown ones are ignored.
#[derive(Debug, Deserialize)]
pub(super) struct PaymentData {
    pub tenant_id: Option<String>,
    pub payment_id: Option<String>,
    pub customer_id: Option<String>,
    pub vendor_id: Option<String>,
    pub currency: Option<String>,
    /// Only on `vendor_payment.allocated`.
    pub cause: Option<String>,
    /// Only read from `customer_payment.posted`.
    pub unallocated_amount: Option<String>,
    #[serde(default)]
    pub allocations: Vec<PaymentLine>,
}
