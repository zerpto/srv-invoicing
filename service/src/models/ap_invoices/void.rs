use loco_rs::{app::AppContext, prelude::*};
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::JournalSourceType;

use super::{BillError, Model};
use crate::{
    grpc::peers::{self, ReversalOutcome},
    models::Status,
};

impl Model {
    /// Voids a posted bill, as the monolith: its entry is reversed in
    /// accounting on the tenant's today, it no longer counts as owed, and its
    /// receipts can be billed again. Void is final. Safe to repeat:
    /// accounting reverses an entry at most once.
    ///
    /// # Errors
    ///
    /// `409 invoice_not_posted` or `payment_allocated`, `422
    /// period_closed`, `503` when IAM or accounting cannot answer (the
    /// bill stays posted).
    pub async fn void(self, ctx: &AppContext) -> Result<Self, Problem> {
        let refused = |status: Option<Status>| match status {
            Some(Status::Posted) => None,
            Some(Status::PartiallyPaid | Status::Paid) => Some(BillError::PaymentAllocated),
            _ => Some(BillError::NotPosted),
        };
        if let Some(err) = refused(Status::parse(&self.status)) {
            return Err(err.into());
        }
        if self.journal_entry_id.is_some() {
            let today = peers::tenant(ctx, self.tenant_id).await?.today();
            match peers::reverse_journal_entry(
                ctx,
                self.tenant_id,
                JournalSourceType::ApInvoice,
                self.id,
                today,
            )
            .await?
            {
                ReversalOutcome::Reversed => {}
                ReversalOutcome::PeriodClosed => return Err(BillError::PeriodClosed.into()),
                ReversalOutcome::NotFound => {
                    return Err(ModelError::msg("accounting has no entry for a posted bill").into());
                }
            }
        }
        Ok(self.finish_void(&ctx.db).await??)
    }
}
