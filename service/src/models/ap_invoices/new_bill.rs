use chrono::{Duration, NaiveDate};
use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{check_receipts::check_receipts, check_vendor::check_vendor, BillError, CheckedBill};
use crate::{
    http::IdKind,
    models::invoice_lines::{check_currency, check_lines, LineSide, NewLine},
};

/// A bill as the client sends it, already checked for shape.
#[derive(Debug)]
pub struct NewBill {
    /// API id.
    pub vendor_id: String,
    pub vendor_invoice_number: Option<String>,
    pub invoice_date: NaiveDate,
    /// Defaults from the vendor's payment terms.
    pub due_date: Option<NaiveDate>,
    pub currency: String,
    pub notes: Option<String>,
    pub apply_down_payments: bool,
    /// API id.
    pub document_id: Option<String>,
    pub lines: Vec<NewLine>,
}

impl NewBill {
    /// Checks the currency, vendor, receipts and lines with the services that
    /// own them. Calls peers, so never run it inside a database transaction.
    ///
    /// # Errors
    ///
    /// `409` or `422` for a refused bill, `503` when a peer cannot answer.
    pub async fn check(self, ctx: &AppContext, tenant_id: Uuid) -> Result<CheckedBill, Problem> {
        check_currency(ctx, tenant_id, &self.currency, LineSide::Purchase).await?;
        let (vendor_id, terms) = check_vendor(ctx, tenant_id, &self.vendor_id).await?;
        let receipts = check_receipts(ctx, tenant_id, vendor_id, &self.lines, None).await?;
        let priced = check_lines(ctx, tenant_id, LineSide::Purchase, self.lines, &receipts).await?;
        let document_id = self
            .document_id
            .map(|id| {
                IdKind::InvoiceDocument
                    .ids()
                    .parse(&id)
                    .ok_or(BillError::UnknownDocument)
            })
            .transpose()?;
        let due_date = self
            .due_date
            .unwrap_or_else(|| self.invoice_date + Duration::days(i64::from(terms)));
        Ok(CheckedBill {
            vendor_id,
            vendor_invoice_number: self.vendor_invoice_number,
            invoice_date: self.invoice_date,
            due_date,
            currency: self.currency,
            notes: self.notes,
            apply_down_payments: self.apply_down_payments,
            document_id,
            priced,
        })
    }
}
