use std::collections::HashMap;

use chrono::{Duration, NaiveDate};
use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{check_customer::check_customer, CheckedInvoice};
use crate::models::invoice_lines::{check_currency, check_lines, LineSide, NewLine};

/// An invoice as the client sends it, already checked for shape.
#[derive(Debug)]
pub struct NewInvoice {
    /// API id.
    pub customer_id: String,
    pub invoice_date: NaiveDate,
    /// Defaults from the customer's payment terms.
    pub due_date: Option<NaiveDate>,
    pub currency: String,
    pub notes: Option<String>,
    pub lines: Vec<NewLine>,
}

impl NewInvoice {
    /// Checks the currency, customer and lines with the services that own
    /// them, in the monolith's order. Calls peers, so never run it inside a
    /// database transaction.
    ///
    /// # Errors
    ///
    /// `422` for a refused invoice, `503` when a peer cannot answer.
    pub async fn check(self, ctx: &AppContext, tenant_id: Uuid) -> Result<CheckedInvoice, Problem> {
        check_currency(ctx, tenant_id, &self.currency, LineSide::Sales).await?;
        let (customer_id, terms) = check_customer(ctx, tenant_id, &self.customer_id).await?;
        let priced =
            check_lines(ctx, tenant_id, LineSide::Sales, self.lines, &HashMap::new()).await?;
        let due_date = self
            .due_date
            .unwrap_or_else(|| self.invoice_date + Duration::days(i64::from(terms)));
        Ok(CheckedInvoice {
            customer_id,
            invoice_date: self.invoice_date,
            due_date,
            currency: self.currency,
            notes: self.notes,
            priced,
        })
    }
}
