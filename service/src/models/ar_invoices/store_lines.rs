use loco_rs::prelude::*;

use super::Model;
use crate::models::{ar_invoice_lines, invoice_lines::PricedLine};

impl Model {
    /// Inserts the invoice's lines in the order given.
    ///
    /// A line a change keeps keeps its id. A line made from a delivery keeps its source and claims
    /// its delivery line (`active_delivery_line_id`): call this only for an invoice that is not
    /// void.
    pub(super) async fn store_lines<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        invoice_id: Uuid,
        lines: &[PricedLine],
    ) -> Result<(), DbErr> {
        for (position, line) in (1_i64..).zip(lines) {
            let source = line.delivery.as_ref();
            ar_invoice_lines::ActiveModel {
                id: line.id.map_or(ActiveValue::NotSet, ActiveValue::set),
                tenant_id: ActiveValue::set(tenant_id),
                ar_invoice_id: ActiveValue::set(invoice_id),
                position: ActiveValue::set(position),
                item_id: ActiveValue::set(line.item_id),
                account_id: ActiveValue::set(line.account_id),
                description: ActiveValue::set(line.description.clone()),
                quantity: ActiveValue::set(line.quantity),
                unit_price: ActiveValue::set(line.unit_price),
                line_subtotal: ActiveValue::set(line.subtotal),
                line_tax: ActiveValue::set(line.tax),
                line_total: ActiveValue::set(line.subtotal + line.tax),
                sales_order_id: ActiveValue::set(source.map(|s| s.sales_order_id)),
                sales_order_line_id: ActiveValue::set(source.map(|s| s.sales_order_line_id)),
                delivery_id: ActiveValue::set(source.map(|s| s.delivery_id)),
                delivery_line_id: ActiveValue::set(source.map(|s| s.delivery_line_id)),
                active_delivery_line_id: ActiveValue::set(source.map(|s| s.delivery_line_id)),
                delivered_quantity: ActiveValue::set(source.map(|s| s.delivered_quantity)),
                ..Default::default()
            }
            .insert(db)
            .await?;
        }
        Ok(())
    }
}
