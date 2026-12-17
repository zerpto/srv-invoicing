use loco_rs::{app::AppContext, prelude::*};
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::JournalSourceType;

use super::{InvoiceError, Model};
use crate::{
    grpc::peers::{self, ReversalOutcome},
    models::Status,
};

impl Model {
    /// Voids a posted invoice, as the monolith: its entry is reversed in accounting on the tenant's
    /// today, and it no longer counts as owed.
    ///
    /// Void is final. Safe to repeat: accounting reverses an entry at most once.
    ///
    /// # Errors
    ///
    /// `409 invoice_not_voidable` or `payment_allocated`, `422
    /// period_closed`, `503` when IAM or accounting cannot answer (the
    /// invoice stays posted).
    pub async fn void(self, ctx: &AppContext) -> Result<Self, Problem> {
        let refused = |status: Option<Status>| match status {
            Some(Status::Posted) => None,
            Some(Status::PartiallyPaid | Status::Paid) => Some(InvoiceError::PaymentAllocated),
            _ => Some(InvoiceError::NotVoidable),
        };
        if let Some(err) = refused(Status::parse(&self.status)) {
            return Err(err.into());
        }
        // The tenant's today: the reversal is booked on it, and the void
        // event says it.
        let today = peers::tenant(ctx, self.tenant_id).await?.today();
        if self.journal_entry_id.is_some() {
            match peers::reverse_journal_entry(
                ctx,
                self.tenant_id,
                JournalSourceType::ArInvoice,
                self.id,
                today,
            )
            .await?
            {
                ReversalOutcome::Reversed => {}
                ReversalOutcome::PeriodClosed => return Err(InvoiceError::PeriodClosed.into()),
                ReversalOutcome::NotFound => {
                    return Err(
                        ModelError::msg("accounting has no entry for a posted invoice").into(),
                    );
                }
            }
        }
        Ok(self.finish_void(&ctx.db, today).await??)
    }
}
