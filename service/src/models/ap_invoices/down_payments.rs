use std::collections::BTreeSet;

use loco_rs::{app::AppContext, prelude::*};
use zerpto_core::http::problem::Problem;

use super::{BillError, Model};
use crate::{
    grpc::peers::{self, DownPaymentOutcome, DownPaymentRequest},
    models::ap_invoice_lines,
};

impl Model {
    /// Asks payment to pay the bill with the unapplied down payments of the
    /// orders its receipts belong to (the monolith's `use_down_payments`), up
    /// to the total, dated on the invoice date. Returns what was applied;
    /// nothing when no line is for a receipt. Payment applies them at most
    /// once per bill, so asking again is safe.
    ///
    /// # Errors
    ///
    /// `422` when payment refuses, `503 dependency_unavailable`.
    pub(super) async fn down_payments(
        &self,
        ctx: &AppContext,
        lines: &[ap_invoice_lines::Model],
    ) -> Result<Decimal, Problem> {
        let order_ids: Vec<Uuid> = lines
            .iter()
            .filter_map(|l| l.purchase_order_id)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        if order_ids.is_empty() {
            return Ok(Decimal::ZERO);
        }
        let outcome = peers::apply_down_payments(
            ctx,
            &DownPaymentRequest {
                tenant_id: self.tenant_id,
                ap_invoice_id: self.id,
                vendor_id: self.vendor_id,
                purchase_order_ids: &order_ids,
                amount: self.total,
                currency: &self.currency,
                date: self.invoice_date,
            },
        )
        .await?;
        match outcome {
            DownPaymentOutcome::Applied(applied) => Ok(applied),
            DownPaymentOutcome::PeriodClosed => Err(BillError::PeriodClosed.into()),
            DownPaymentOutcome::PayableAccountMissing => {
                Err(BillError::PayableAccountMissing.into())
            }
            DownPaymentOutcome::AdvanceAccountMissing => {
                Err(BillError::AdvanceAccountMissing.into())
            }
            DownPaymentOutcome::CurrencyMismatch => Err(BillError::CurrencyMismatch.into()),
        }
    }
}
