use chrono::NaiveDate;
use uuid::Uuid;

use crate::models::invoice_lines::PricedLines;

/// A change the peers have accepted, ready to store.
#[derive(Debug)]
pub struct CheckedChanges {
    pub vendor_id: Option<Uuid>,
    pub vendor_invoice_number: Option<Option<String>>,
    pub invoice_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
    pub currency: Option<String>,
    pub notes: Option<Option<String>>,
    pub apply_down_payments: Option<bool>,
    /// Checked when the bill is stored.
    pub document_id: Option<Option<Uuid>>,
    pub priced: Option<PricedLines>,
}
