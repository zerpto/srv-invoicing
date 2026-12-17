use sea_orm::prelude::Decimal;
use zerpto_core::http::problem::Problem;

use crate::{
    grpc::peers::{DeliveryLineRef, Peer, SalesOrderRef},
    models::invoice_lines::{DeliverySource, LineError, PricedLine, PricedLines},
};

/// One invoice line per delivery line, in the order given: the delivered quantity, with the item,
/// description, unit price and account of the sales order line it delivers.
///
/// The order sends no tax rate, so no line carries tax. Each line keeps its source and the
/// delivered quantity.
///
/// The item and account come from the order as they are; accounting refuses
/// an account it cannot book to when the invoice is posted, as for an
/// account an item gives.
///
/// # Errors
///
/// `422 invalid_line` for an amount too large to store, `503` when a delivery
/// line delivers a line the order does not have.
pub(super) fn price_deliveries(
    order: &SalesOrderRef,
    deliveries: &[DeliveryLineRef],
) -> Result<PricedLines, Problem> {
    let mut lines = Vec::with_capacity(deliveries.len());
    for delivered in deliveries {
        let ordered = order
            .lines
            .get(&delivered.sales_order_line_id)
            .ok_or_else(|| {
                Peer::Fulfillment.malformed("a delivery line of an unknown order line")
            })?;
        let subtotal = delivered
            .quantity
            .checked_mul(ordered.unit_price)
            .ok_or(LineError::AmountTooLarge)?
            .round_dp(2);
        lines.push(PricedLine {
            id: None,
            item_id: ordered.item_id,
            account_id: ordered.account_id,
            description: ordered.description.clone(),
            quantity: delivered.quantity,
            unit_price: ordered.unit_price,
            subtotal,
            tax: Decimal::ZERO,
            receipt: None,
            delivery: Some(DeliverySource {
                sales_order_id: order.sales_order_id,
                sales_order_line_id: delivered.sales_order_line_id,
                delivery_id: delivered.delivery_id,
                delivery_line_id: delivered.line_id,
                delivered_quantity: delivered.quantity,
            }),
        });
    }
    Ok(PricedLines::of(lines)?)
}
