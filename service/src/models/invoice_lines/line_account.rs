use std::{collections::HashMap, hash::BuildHasher};

use uuid::Uuid;

use super::{LineError, LineSide, NewLine, ReceiptSnapshot};
use crate::{grpc::peers::PeerItem, http::IdKind};

/// The account a line is booked to, as the monolith's `price`: the line's own account, which must
/// accept postings; otherwise the item's account for this side; on a bill, otherwise the ordered
/// line's account.
///
/// An account taken from the item or the order is not checked here; accounting refuses it when the
/// document is posted, as it did in the monolith.
pub(super) fn line_account<S: BuildHasher>(
    line: &NewLine,
    item: Option<&PeerItem>,
    receipt: Option<&ReceiptSnapshot>,
    side: LineSide,
    accounts: &HashMap<Uuid, bool, S>,
) -> Result<Uuid, LineError> {
    let unknown = LineError::UnknownAccount(side);
    if let Some(api_id) = &line.account_id {
        return IdKind::Account
            .ids()
            .parse(api_id)
            .filter(|id| accounts.get(id).copied().unwrap_or(false))
            .ok_or(unknown);
    }
    item.and_then(|item| side.default_account(item))
        .or_else(|| receipt.and_then(|receipt| receipt.ordered_account_id))
        .ok_or(unknown)
}
