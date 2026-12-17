use std::{
    collections::{BTreeSet, HashMap},
    hash::BuildHasher,
};

use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{price_lines, LineSide, NewLine, PricedLines, ReceiptSnapshot};
use crate::{grpc::peers, http::IdKind};

/// Asks inventory about the items and accounting about the accounts the lines
/// name, then prices the lines. Calls peers, so never run it inside a database
/// transaction.
///
/// # Errors
///
/// `422` for a refused line, `503` when a peer cannot answer.
pub async fn check_lines<S: BuildHasher + Sync>(
    ctx: &AppContext,
    tenant_id: Uuid,
    side: LineSide,
    lines: Vec<NewLine>,
    receipts: &HashMap<Uuid, ReceiptSnapshot, S>,
) -> Result<PricedLines, Problem> {
    let item_ids: BTreeSet<Uuid> = lines
        .iter()
        .filter_map(|line| line.item_id.as_deref())
        .filter_map(|id| IdKind::Item.ids().parse(id))
        .collect();
    let item_ids: Vec<Uuid> = item_ids.into_iter().collect();
    let items = peers::items(ctx, tenant_id, &item_ids).await?;

    // Only the accounts the lines name are asked about, as the monolith
    // looked up only those.
    let account_ids: BTreeSet<Uuid> = lines
        .iter()
        .filter_map(|line| line.account_id.as_deref())
        .filter_map(|id| IdKind::Account.ids().parse(id))
        .collect();
    let account_ids: Vec<Uuid> = account_ids.into_iter().collect();
    let accounts = peers::postable_accounts(ctx, tenant_id, &account_ids).await?;

    Ok(price_lines(lines, side, &items, &accounts, receipts)?)
}
