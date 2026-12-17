use chrono::NaiveDate;
use loco_rs::app::AppContext;
use zerpto_core::http::problem::Problem;

use super::{
    check_receipts::check_receipts, check_vendor::check_vendor, BillError, CheckedChanges, Model,
};
use crate::{
    http::IdKind,
    models::invoice_lines::{check_currency, check_lines, LineSide, NewLine},
};

/// A change to a draft. Every field is optional; a present `None` clears the
/// value, and `lines` replaces the whole list. Without a new `due_date`, the
/// stored one stays.
#[derive(Debug, Default)]
pub struct BillChanges {
    /// API id.
    pub vendor_id: Option<String>,
    pub vendor_invoice_number: Option<Option<String>>,
    pub invoice_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
    pub currency: Option<String>,
    pub notes: Option<Option<String>>,
    pub apply_down_payments: Option<bool>,
    /// API id.
    pub document_id: Option<Option<String>>,
    pub lines: Option<Vec<NewLine>>,
}

impl BillChanges {
    /// Checks what changes with the services that own it.
    ///
    /// As in the monolith, a new vendor without new lines checks the stored lines again, since
    /// their receipts must be for the new vendor's orders. Calls peers, so never run it inside a
    /// database transaction.
    ///
    /// # Errors
    ///
    /// `409` or `422` for a refused change, `503` when a peer cannot answer.
    pub async fn check(self, ctx: &AppContext, bill: &Model) -> Result<CheckedChanges, Problem> {
        let tenant_id = bill.tenant_id;
        if let Some(currency) = &self.currency {
            check_currency(ctx, tenant_id, currency, LineSide::Purchase).await?;
        }
        let new_vendor = match &self.vendor_id {
            Some(id) => Some(check_vendor(ctx, tenant_id, id).await?.0),
            None => None,
        };
        let lines = match (self.lines, new_vendor) {
            (Some(lines), _) => Some(lines),
            (None, Some(_)) => Some(bill.stored_lines(&ctx.db).await?),
            (None, None) => None,
        };
        let priced = match lines {
            Some(lines) => {
                let vendor_id = new_vendor.unwrap_or(bill.vendor_id);
                let receipts =
                    check_receipts(ctx, tenant_id, vendor_id, &lines, Some(bill.id)).await?;
                Some(check_lines(ctx, tenant_id, LineSide::Purchase, lines, &receipts).await?)
            }
            None => None,
        };
        let document_id = self
            .document_id
            .map(|id| {
                id.map(|id| {
                    IdKind::InvoiceDocument
                        .ids()
                        .parse(&id)
                        .ok_or(BillError::UnknownDocument)
                })
                .transpose()
            })
            .transpose()?;
        Ok(CheckedChanges {
            vendor_id: new_vendor,
            vendor_invoice_number: self.vendor_invoice_number,
            invoice_date: self.invoice_date,
            due_date: self.due_date,
            currency: self.currency,
            notes: self.notes,
            apply_down_payments: self.apply_down_payments,
            document_id,
            priced,
        })
    }
}
