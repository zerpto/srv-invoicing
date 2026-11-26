use loco_rs::{app::AppContext, prelude::*};
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::ControlAccountRole;

use super::{BillError, MatchStatus, Model};
use crate::{
    grpc::peers::{self, PostingOutcome},
    models::{Freeze, Status},
};

impl Model {
    /// Posts a draft: Dr expense, Cr Accounts Payable, booked in accounting;
    /// then, when the bill asks for it, payment applies the down payments of
    /// its orders; then the bill is marked posted with what is left to pay.
    /// Safe to repeat: the draft is frozen first, and accounting and payment
    /// each act at most once per bill, so a retry after a lost answer
    /// finishes the same posting. Accounting refusing the entry unfreezes the
    /// draft; payment refusing leaves it frozen with its entry booked, to be
    /// posted again once the cause is fixed.
    ///
    /// # Errors
    ///
    /// `409` or `422` for a refused posting, `503` when accounting or payment
    /// cannot answer (the bill stays frozen; post it again).
    pub async fn confirm(self, ctx: &AppContext) -> Result<Self, Problem> {
        if self.status != Status::Draft.as_str() {
            return Err(BillError::NotDraft.into());
        }
        // Before the payable account, as in the monolith; checked again in
        // `freeze`.
        if MatchStatus::of(&self.lines(&ctx.db).await?) == MatchStatus::ExceedsTolerance {
            return Err(BillError::ThreeWayMismatch.into());
        }
        let payable = match self.payable_account_id {
            Some(id) => Some(id),
            None if self.total > Decimal::ZERO => Some(
                peers::control_account(ctx, self.tenant_id, ControlAccountRole::AccountsPayable)
                    .await?
                    .ok_or(BillError::PayableAccountMissing)?,
            ),
            None => None,
        };
        let frozen = match self.freeze(&ctx.db, payable).await?? {
            Freeze::Booked(bill) => return Ok(bill),
            Freeze::Frozen(bill) => bill,
        };
        let account = frozen
            .payable_account_id
            .ok_or_else(|| ModelError::msg("a frozen bill has no payable account"))?;
        let lines = frozen.lines(&ctx.db).await?;
        let posting = frozen.journal_posting(account, &lines);
        let entry = match peers::post_journal_entry(ctx, &posting).await? {
            PostingOutcome::Posted(id) => id,
            PostingOutcome::SourceConflict | PostingOutcome::SourceReversed => {
                return Err(BillError::PostingConflict.into());
            }
            refused => {
                frozen.release(&ctx.db).await?;
                // The monolith's `from_entry`.
                return Err(match refused {
                    PostingOutcome::PeriodClosed => BillError::PeriodClosed,
                    PostingOutcome::CurrencyMismatch => BillError::CurrencyMismatch,
                    _ => BillError::UnknownAccount,
                }
                .into());
            }
        };
        let applied = if frozen.apply_down_payments {
            frozen.down_payments(ctx, &lines).await?
        } else {
            Decimal::ZERO
        };
        Ok(frozen.finish_posting(&ctx.db, entry, applied).await??)
    }
}
