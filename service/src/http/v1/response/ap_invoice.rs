use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::helpers::format_amount;

use super::InvoiceLine;
use crate::{http::IdKind, models::ap_invoices::Detail};

/// A vendor bill with its lines and totals (`ApInvoice` in the API contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct ApInvoice {
    pub id: String,
    pub number: String,
    pub vendor_id: String,
    pub vendor_invoice_number: Option<String>,
    pub status: String,
    pub invoice_date: NaiveDate,
    pub due_date: NaiveDate,
    pub currency: String,
    pub notes: Option<String>,
    pub lines: Vec<InvoiceLine>,
    pub subtotal: String,
    pub tax_total: String,
    pub total: String,
    pub amount_due: String,
    /// The entry booked on posting (`jen-`), owned by accounting.
    pub journal_entry_id: Option<String>,
    /// The goods receipts the lines cover (`gr-`).
    pub receipt_ids: Vec<String>,
    /// The uploaded vendor invoice file (`doc-`).
    pub document_id: Option<String>,
    pub apply_down_payments: bool,
    pub match_status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Detail> for ApInvoice {
    fn from(detail: Detail) -> Self {
        let bill = detail.bill;
        Self {
            id: IdKind::ApInvoice.ids().encode(&bill.id),
            number: bill.number,
            vendor_id: IdKind::Vendor.ids().encode(&bill.vendor_id),
            vendor_invoice_number: bill.vendor_invoice_number,
            status: bill.status,
            invoice_date: bill.invoice_date,
            due_date: bill.due_date,
            currency: bill.currency,
            notes: bill.notes,
            lines: detail.lines.into_iter().map(Into::into).collect(),
            subtotal: format_amount(&bill.subtotal),
            tax_total: format_amount(&bill.tax_total),
            total: format_amount(&bill.total),
            amount_due: format_amount(&bill.amount_due),
            journal_entry_id: bill
                .journal_entry_id
                .map(|id| IdKind::JournalEntry.ids().encode(&id)),
            receipt_ids: detail
                .receipt_ids
                .iter()
                .map(|id| IdKind::GoodsReceipt.ids().encode(id))
                .collect(),
            document_id: bill
                .document_id
                .map(|id| IdKind::InvoiceDocument.ids().encode(&id)),
            apply_down_payments: bill.apply_down_payments,
            match_status: detail.match_status.as_str().to_string(),
            created_at: bill.created_at.with_timezone(&Utc),
            updated_at: bill.updated_at.with_timezone(&Utc),
        }
    }
}
