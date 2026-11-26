use chrono::NaiveDate;
use uuid::Uuid;

use crate::models::invoice_lines::PricedLines;

/// A new bill the peers have accepted, ready to store.
#[derive(Debug)]
pub struct CheckedBill {
    pub vendor_id: Uuid,
    pub vendor_invoice_number: Option<String>,
    pub invoice_date: NaiveDate,
    /// From the request, or the invoice date plus the vendor's terms.
    pub due_date: NaiveDate,
    pub currency: String,
    pub notes: Option<String>,
    pub apply_down_payments: bool,
    /// Checked when the bill is stored.
    pub document_id: Option<Uuid>,
    pub priced: PricedLines,
}
