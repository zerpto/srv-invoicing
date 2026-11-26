use chrono::NaiveDate;
use uuid::Uuid;

use crate::models::invoice_lines::PricedLines;

/// A new invoice the peers have accepted, ready to store.
#[derive(Debug)]
pub struct CheckedInvoice {
    pub customer_id: Uuid,
    pub invoice_date: NaiveDate,
    /// From the request, or the invoice date plus the customer's terms.
    pub due_date: NaiveDate,
    pub currency: String,
    pub notes: Option<String>,
    pub priced: PricedLines,
}
