use std::collections::HashMap;

use loco_rs::app::AppContext;
use sea_orm::prelude::Decimal;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::order::v1::{
    sales_orders_client::SalesOrdersClient, GetSalesOrderRequest, SalesOrderStatus,
};

use super::{Peer, PeerClients, SalesOrderLineRef, SalesOrderRef};

/// The tenant's sales order with its lines, from order; `None` when the
/// tenant has no such order.
///
/// # Errors
///
/// `503 dependency_unavailable`, also when order's answer cannot be used.
pub async fn sales_order(
    ctx: &AppContext,
    tenant_id: Uuid,
    sales_order_id: Uuid,
) -> Result<Option<SalesOrderRef>, Problem> {
    let mut client = SalesOrdersClient::new(PeerClients::require(ctx, Peer::Order)?.order);
    let reply = client
        .get_sales_order(GetSalesOrderRequest {
            tenant_id: tenant_id.to_string(),
            sales_order_id: sales_order_id.to_string(),
        })
        .await
        .map_err(|status| Peer::Order.failed(&status))?
        .into_inner();
    let Some(order) = reply.sales_order else {
        return Ok(None);
    };
    let uuid =
        |text: &str| Uuid::parse_str(text).map_err(|_| Peer::Order.malformed("malformed id"));
    let invoiceable = match order.status() {
        SalesOrderStatus::Confirmed
        | SalesOrderStatus::PartiallyDelivered
        | SalesOrderStatus::Delivered
        | SalesOrderStatus::Invoiced => true,
        SalesOrderStatus::Draft | SalesOrderStatus::Cancelled => false,
        SalesOrderStatus::Unspecified => {
            return Err(Peer::Order.malformed("sales order status unspecified"));
        }
    };
    if uuid(&order.sales_order_id)? != sales_order_id {
        return Err(Peer::Order.malformed("another sales order than asked"));
    }
    let mut lines = HashMap::with_capacity(order.lines.len());
    for line in &order.lines {
        let unit_price = line
            .unit_price
            .parse::<Decimal>()
            .map_err(|_| Peer::Order.malformed("malformed unit price"))?;
        lines.insert(
            uuid(&line.line_id)?,
            SalesOrderLineRef {
                item_id: line.item_id.as_deref().map(uuid).transpose()?,
                description: line.description.clone(),
                unit_price,
                // Every line is booked to an account; one without is an
                // answer this service cannot use.
                account_id: uuid(&line.account_id)?,
            },
        );
    }
    Ok(Some(SalesOrderRef {
        sales_order_id,
        number: order.number.clone(),
        invoiceable,
        customer_id: uuid(&order.customer_id)?,
        currency: order.currency.clone(),
        lines,
    }))
}
