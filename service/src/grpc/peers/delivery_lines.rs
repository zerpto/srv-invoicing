use loco_rs::app::AppContext;
use sea_orm::prelude::Decimal;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::fulfillment::v1::{
    deliveries_client::DeliveriesClient, DeliveryStatus, ListPostedDeliveryLinesRequest,
};

use super::{DeliveryLineRef, Peer, PeerClients};

/// The delivery lines of the tenant's sales order, from fulfillment, in the
/// order fulfillment gives them (oldest delivery first). Without
/// `delivery_ids` (no duplicates, at most 100) they are the lines of every
/// posted delivery of the order; with them, the lines of exactly those
/// deliveries of the order, whatever their status (a delivery the tenant or
/// the order does not have is left out).
///
/// # Errors
///
/// `503 dependency_unavailable`, also when fulfillment's answer cannot be
/// used.
pub async fn delivery_lines(
    ctx: &AppContext,
    tenant_id: Uuid,
    sales_order_id: Uuid,
    delivery_ids: &[Uuid],
) -> Result<Vec<DeliveryLineRef>, Problem> {
    let mut client =
        DeliveriesClient::new(PeerClients::require(ctx, Peer::Fulfillment)?.fulfillment);
    let reply = client
        .list_posted_delivery_lines(ListPostedDeliveryLinesRequest {
            tenant_id: tenant_id.to_string(),
            sales_order_id: sales_order_id.to_string(),
            delivery_ids: delivery_ids.iter().map(Uuid::to_string).collect(),
        })
        .await
        .map_err(|status| Peer::Fulfillment.failed(&status))?
        .into_inner();
    let uuid =
        |text: &str| Uuid::parse_str(text).map_err(|_| Peer::Fulfillment.malformed("malformed id"));
    let mut lines = Vec::with_capacity(reply.lines.len());
    for line in reply.lines {
        let posted = match line.status() {
            DeliveryStatus::Posted => true,
            DeliveryStatus::Draft => false,
            DeliveryStatus::Unspecified => {
                return Err(Peer::Fulfillment.malformed("delivery status unspecified"));
            }
        };
        if uuid(&line.sales_order_id)? != sales_order_id {
            return Err(Peer::Fulfillment.malformed("a delivery of another sales order"));
        }
        let quantity = line
            .quantity
            .parse::<Decimal>()
            .ok()
            .filter(|quantity| *quantity > Decimal::ZERO)
            .ok_or_else(|| Peer::Fulfillment.malformed("malformed quantity"))?;
        lines.push(DeliveryLineRef {
            line_id: uuid(&line.line_id)?,
            delivery_id: uuid(&line.delivery_id)?,
            posted,
            sales_order_line_id: uuid(&line.sales_order_line_id)?,
            item_id: line.item_id.as_deref().map(uuid).transpose()?,
            quantity,
        });
    }
    Ok(lines)
}
