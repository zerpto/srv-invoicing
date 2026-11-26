use std::collections::HashMap;

use loco_rs::app::AppContext;
use sea_orm::prelude::Decimal;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::order::v1::{
    purchase_orders_client::PurchaseOrdersClient, BatchGetPurchaseOrderLinesRequest,
};

use super::{OrderLineRef, Peer, PeerClients};

/// The tenant's purchase order lines among `line_ids` (no duplicates), from
/// order. An id the tenant does not have is left out. Nothing is asked for an
/// empty list.
///
/// # Errors
///
/// `503 dependency_unavailable`.
pub async fn purchase_order_lines(
    ctx: &AppContext,
    tenant_id: Uuid,
    line_ids: &[Uuid],
) -> Result<HashMap<Uuid, OrderLineRef>, Problem> {
    // The most ids the contract takes in one call.
    const BATCH: usize = 500;

    let mut found = HashMap::new();
    if line_ids.is_empty() {
        return Ok(found);
    }
    let mut client = PurchaseOrdersClient::new(PeerClients::require(ctx, Peer::Order)?.order);
    let uuid =
        |text: &str| Uuid::parse_str(text).map_err(|_| Peer::Order.malformed("malformed id"));
    for batch in line_ids.chunks(BATCH) {
        let reply = client
            .batch_get_purchase_order_lines(BatchGetPurchaseOrderLinesRequest {
                tenant_id: tenant_id.to_string(),
                line_ids: batch.iter().map(Uuid::to_string).collect(),
            })
            .await
            .map_err(|status| Peer::Order.failed(&status))?
            .into_inner();
        for line in reply.lines {
            let unit_price = line
                .unit_price
                .parse::<Decimal>()
                .map_err(|_| Peer::Order.malformed("malformed unit price"))?;
            let account_id = if line.account_id.is_empty() {
                None
            } else {
                Some(uuid(&line.account_id)?)
            };
            found.insert(
                uuid(&line.line_id)?,
                OrderLineRef {
                    purchase_order_id: uuid(&line.purchase_order_id)?,
                    vendor_id: uuid(&line.vendor_id)?,
                    unit_price,
                    account_id,
                },
            );
        }
    }
    Ok(found)
}
