use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::helpers::format_amount;

use super::ArInvoiceLine;
use crate::{http::IdKind, models::ar_invoices::Detail};

/// A customer invoice with its lines and totals (`ArInvoice` in the API
/// contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct ArInvoice {
    pub id: String,
    pub number: String,
    pub customer_id: String,
    pub status: String,
    pub invoice_date: NaiveDate,
    pub due_date: NaiveDate,
    pub currency: String,
    pub notes: Option<String>,
    pub lines: Vec<ArInvoiceLine>,
    pub subtotal: String,
    pub tax_total: String,
    pub total: String,
    pub amount_due: String,
    /// The entry booked on posting (`jen-`), owned by accounting.
    pub journal_entry_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Detail> for ArInvoice {
    fn from(detail: Detail) -> Self {
        let invoice = detail.invoice;
        Self {
            id: IdKind::ArInvoice.ids().encode(&invoice.id),
            number: invoice.number,
            customer_id: IdKind::Customer.ids().encode(&invoice.customer_id),
            status: invoice.status,
            invoice_date: invoice.invoice_date,
            due_date: invoice.due_date,
            currency: invoice.currency,
            notes: invoice.notes,
            lines: detail.lines.into_iter().map(Into::into).collect(),
            subtotal: format_amount(&invoice.subtotal),
            tax_total: format_amount(&invoice.tax_total),
            total: format_amount(&invoice.total),
            amount_due: format_amount(&invoice.amount_due),
            journal_entry_id: invoice
                .journal_entry_id
                .map(|id| IdKind::JournalEntry.ids().encode(&id)),
            created_at: invoice.created_at.with_timezone(&Utc),
            updated_at: invoice.updated_at.with_timezone(&Utc),
        }
    }
}
