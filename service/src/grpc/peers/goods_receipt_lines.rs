use std::collections::HashMap;

use loco_rs::app::AppContext;
use sea_orm::prelude::Decimal;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::fulfillment::v1::{
    goods_receipts_client::GoodsReceiptsClient, BatchGetGoodsReceiptLinesRequest,
    GoodsReceiptStatus,
};

use super::{Peer, PeerClients, ReceiptLineRef};

/// The tenant's goods receipt lines among `line_ids` (no duplicates), from
/// fulfillment. An id the tenant does not have is left out. Nothing is asked
/// for an empty list.
///
/// # Errors
///
/// `503 dependency_unavailable`.
pub async fn goods_receipt_lines(
    ctx: &AppContext,
    tenant_id: Uuid,
    line_ids: &[Uuid],
) -> Result<HashMap<Uuid, ReceiptLineRef>, Problem> {
    // The most ids the contract takes in one call.
    const BATCH: usize = 500;

    let mut found = HashMap::new();
    if line_ids.is_empty() {
        return Ok(found);
    }
    let mut client =
        GoodsReceiptsClient::new(PeerClients::require(ctx, Peer::Fulfillment)?.fulfillment);
    let uuid =
        |text: &str| Uuid::parse_str(text).map_err(|_| Peer::Fulfillment.malformed("malformed id"));
    for batch in line_ids.chunks(BATCH) {
        let reply = client
            .batch_get_goods_receipt_lines(BatchGetGoodsReceiptLinesRequest {
                tenant_id: tenant_id.to_string(),
                line_ids: batch.iter().map(Uuid::to_string).collect(),
            })
            .await
            .map_err(|status| Peer::Fulfillment.failed(&status))?
            .into_inner();
        for line in reply.lines {
            let posted = match line.status() {
                GoodsReceiptStatus::Posted => true,
                GoodsReceiptStatus::Draft | GoodsReceiptStatus::Cancelled => false,
                GoodsReceiptStatus::Unspecified => {
                    return Err(Peer::Fulfillment.malformed("receipt status unspecified"));
                }
            };
            let quantity = line
                .quantity
                .parse::<Decimal>()
                .map_err(|_| Peer::Fulfillment.malformed("malformed quantity"))?;
            found.insert(
                uuid(&line.line_id)?,
                ReceiptLineRef {
                    goods_receipt_id: uuid(&line.goods_receipt_id)?,
                    posted,
                    purchase_order_id: uuid(&line.purchase_order_id)?,
                    purchase_order_line_id: uuid(&line.purchase_order_line_id)?,
                    item_id: line.item_id.as_deref().map(uuid).transpose()?,
                    quantity,
                },
            );
        }
    }
    Ok(found)
}
