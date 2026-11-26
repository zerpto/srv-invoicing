use serde::Deserialize;

/// One allocation in a payment event.
#[derive(Debug, Deserialize)]
pub(super) struct PaymentLine {
    pub invoice_id: Option<String>,
    pub amount: Option<String>,
    pub allocation_id: Option<String>,
}
