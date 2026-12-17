use loco_rs::{app::AppContext, prelude::*};
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::ControlAccountRole;

use super::{InvoiceError, Model};
use crate::{
    grpc::peers::{self, PostingOutcome},
    models::{Freeze, Status},
};

impl Model {
    /// Posts a draft: Dr Accounts Receivable, Cr revenue, booked in accounting.
    ///
    /// Safe to repeat: the draft is frozen first, and accounting books an invoice at most once, so
    /// a retry after a lost answer finishes the same posting. Accounting refusing the entry
    /// unfreezes the draft.
    ///
    /// # Errors
    ///
    /// `409` or `422` for a refused posting, `503` when accounting cannot
    /// answer (the invoice stays frozen; post it again).
    pub async fn confirm(self, ctx: &AppContext) -> Result<Self, Problem> {
        if self.status != Status::Draft.as_str() {
            return Err(InvoiceError::NotPostable.into());
        }
        let receivable = match self.receivable_account_id {
            Some(id) => Some(id),
            None if self.total > Decimal::ZERO => Some(
                peers::control_account(ctx, self.tenant_id, ControlAccountRole::AccountsReceivable)
                    .await?
                    .ok_or(InvoiceError::ReceivableAccountMissing)?,
            ),
            None => None,
        };
        let frozen = match self.freeze(&ctx.db, receivable).await?? {
            Freeze::Booked(invoice) => return Ok(invoice),
            Freeze::Frozen(invoice) => invoice,
        };
        let account = frozen
            .receivable_account_id
            .ok_or_else(|| ModelError::msg("a frozen invoice has no receivable account"))?;
        let lines = frozen.lines(&ctx.db).await?;
        let posting = frozen.journal_posting(account, &lines);
        let entry = match peers::post_journal_entry(ctx, &posting).await? {
            PostingOutcome::Posted(id) => id,
            PostingOutcome::SourceConflict | PostingOutcome::SourceReversed => {
                return Err(InvoiceError::PostingConflict.into());
            }
            refused => {
                frozen.release(&ctx.db).await?;
                // The monolith's `from_entry`.
                return Err(match refused {
                    PostingOutcome::PeriodClosed => InvoiceError::PeriodClosed,
                    PostingOutcome::CurrencyMismatch => InvoiceError::CurrencyMismatch,
                    _ => InvoiceError::UnknownAccount,
                }
                .into());
            }
        };
        Ok(frozen.finish_posting(&ctx.db, entry).await??)
    }
}
