use std::collections::HashMap;

use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::inventory::v1::{items_client::ItemsClient, BatchGetItemsRequest, ItemStatus};

use super::{Peer, PeerClients, PeerItem};

/// The tenant's items among `item_ids` (no duplicates), from inventory. An id
/// the tenant does not have is left out. Nothing is asked for an empty list.
///
/// # Errors
///
/// `503 dependency_unavailable`.
pub async fn items(
    ctx: &AppContext,
    tenant_id: Uuid,
    item_ids: &[Uuid],
) -> Result<HashMap<Uuid, PeerItem>, Problem> {
    // The most ids the contract takes in one call.
    const BATCH: usize = 500;

    let mut found = HashMap::new();
    if item_ids.is_empty() {
        return Ok(found);
    }
    let mut client = ItemsClient::new(PeerClients::require(ctx, Peer::Inventory)?.inventory);
    // An id the service cannot read is a broken answer, not a missing one.
    let uuid =
        |text: &str| Uuid::parse_str(text).map_err(|_| Peer::Inventory.malformed("malformed id"));
    for batch in item_ids.chunks(BATCH) {
        let reply = client
            .batch_get_items(BatchGetItemsRequest {
                tenant_id: tenant_id.to_string(),
                item_ids: batch.iter().map(Uuid::to_string).collect(),
            })
            .await
            .map_err(|status| Peer::Inventory.failed(&status))?
            .into_inner();
        for item in reply.items {
            let active = match item.status() {
                ItemStatus::Active => true,
                ItemStatus::Archived => false,
                ItemStatus::Unspecified => {
                    return Err(Peer::Inventory.malformed("item status unspecified"));
                }
            };
            found.insert(
                uuid(&item.item_id)?,
                PeerItem {
                    active,
                    purchase_account_id: item
                        .purchase_account_id
                        .as_deref()
                        .map(uuid)
                        .transpose()?,
                    sales_account_id: item.sales_account_id.as_deref().map(uuid).transpose()?,
                },
            );
        }
    }
    Ok(found)
}
