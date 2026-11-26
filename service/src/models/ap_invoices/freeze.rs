use loco_rs::prelude::*;

use super::{BillError, MatchStatus, Model};
use crate::models::{Freeze, Status};

impl Model {
    /// Starts posting a draft, under its row lock. A bill over the three-way
    /// match is refused. A bill with nothing to book (a total of zero) is
    /// posted at once without an entry, as in the monolith. Otherwise the
    /// draft is frozen with `payable` as the account it books to; a draft
    /// frozen before keeps its account, so a retry books exactly what the
    /// first attempt did.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why it was refused; the outer error is a failed
    /// query.
    pub(super) async fn freeze(
        &self,
        db: &DatabaseConnection,
        payable: Option<Uuid>,
    ) -> ModelResult<Result<Freeze<Self>, BillError>> {
        let txn = db.begin().await?;
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        if current.status != Status::Draft.as_str() {
            return Ok(Err(BillError::NotDraft));
        }
        if MatchStatus::of(&current.lines(&txn).await?) == MatchStatus::ExceedsTolerance {
            return Ok(Err(BillError::ThreeWayMismatch));
        }
        if current.total <= Decimal::ZERO {
            let total = current.total;
            let mut bill = current.into_active_model();
            bill.status = ActiveValue::set(Status::Posted.as_str().to_string());
            bill.amount_due = ActiveValue::set(total);
            bill.posting_started_at = ActiveValue::set(None);
            let bill = bill.update(&txn).await?;
            txn.commit().await?;
            return Ok(Ok(Freeze::Booked(bill)));
        }
        if current.posting_started_at.is_some() && current.payable_account_id.is_some() {
            txn.commit().await?;
            return Ok(Ok(Freeze::Frozen(current)));
        }
        // The total was zero when the account was (not) looked up.
        let Some(account) = payable else {
            return Ok(Err(BillError::Changed));
        };
        let mut bill = current.into_active_model();
        bill.posting_started_at = ActiveValue::set(Some(chrono::Utc::now().into()));
        bill.payable_account_id = ActiveValue::set(Some(account));
        let bill = bill.update(&txn).await?;
        txn.commit().await?;
        Ok(Ok(Freeze::Frozen(bill)))
    }
}
