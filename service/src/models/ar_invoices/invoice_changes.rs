use chrono::NaiveDate;
use loco_rs::app::AppContext;
use zerpto_core::http::problem::Problem;

use super::{
    check_customer::check_customer, check_line_changes::check_line_changes, CheckedChanges,
    LineChange, Model,
};
use crate::models::invoice_lines::{check_currency, LineSide};

/// A change to a draft. Every field is optional; `notes: Some(None)` clears
/// the notes, and `lines` replaces the whole list (an empty list leaves the
/// invoice without lines, as in the monolith): a line sent with its `id` is
/// kept, a stored line left out is removed (freeing its delivery line), and a
/// line without `id` is new. Without a new `due_date`, the stored one stays,
/// even when the customer changes.
#[derive(Debug, Default)]
pub struct InvoiceChanges {
    /// API id.
    pub customer_id: Option<String>,
    pub invoice_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
    pub currency: Option<String>,
    pub notes: Option<Option<String>>,
    pub lines: Option<Vec<LineChange>>,
}

impl InvoiceChanges {
    /// Checks what changes with the services that own it. A change to none of
    /// the currency, customer and lines asks nobody. Calls peers, so never
    /// run it inside a database transaction.
    ///
    /// # Errors
    ///
    /// `422` for a refused change, `503` when a peer cannot answer.
    pub async fn check(self, ctx: &AppContext, invoice: &Model) -> Result<CheckedChanges, Problem> {
        let tenant_id = invoice.tenant_id;
        if let Some(currency) = &self.currency {
            check_currency(ctx, tenant_id, currency, LineSide::Sales).await?;
        }
        let customer_id = match &self.customer_id {
            Some(id) => Some(check_customer(ctx, tenant_id, id).await?.0),
            None => None,
        };
        let priced = match self.lines {
            Some(lines) => Some(check_line_changes(ctx, invoice, lines).await?),
            None => None,
        };
        Ok(CheckedChanges {
            customer_id,
            invoice_date: self.invoice_date,
            due_date: self.due_date,
            currency: self.currency,
            notes: self.notes,
            priced,
        })
    }
}
