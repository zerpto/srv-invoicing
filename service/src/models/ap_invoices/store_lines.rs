use loco_rs::prelude::*;

use super::Model;
use crate::models::{ap_invoice_lines, invoice_lines::PricedLine};

impl Model {
    /// Inserts the bill's lines in the order given. A line for a receipt line
    /// claims it (`active_receipt_line_id`) and keeps the receipt's snapshot.
    pub(super) async fn store_lines<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        bill_id: Uuid,
        lines: &[PricedLine],
    ) -> Result<(), DbErr> {
        for (position, line) in (1_i64..).zip(lines) {
            let receipt = line.receipt.as_ref();
            ap_invoice_lines::ActiveModel {
                tenant_id: ActiveValue::set(tenant_id),
                ap_invoice_id: ActiveValue::set(bill_id),
                position: ActiveValue::set(position),
                item_id: ActiveValue::set(line.item_id),
                account_id: ActiveValue::set(line.account_id),
                description: ActiveValue::set(line.description.clone()),
                quantity: ActiveValue::set(line.quantity),
                unit_price: ActiveValue::set(line.unit_price),
                line_subtotal: ActiveValue::set(line.subtotal),
                line_tax: ActiveValue::set(line.tax),
                line_total: ActiveValue::set(line.subtotal + line.tax),
                receipt_line_id: ActiveValue::set(receipt.map(|r| r.receipt_line_id)),
                active_receipt_line_id: ActiveValue::set(receipt.map(|r| r.receipt_line_id)),
                goods_receipt_id: ActiveValue::set(receipt.map(|r| r.goods_receipt_id)),
                purchase_order_id: ActiveValue::set(receipt.map(|r| r.purchase_order_id)),
                purchase_order_line_id: ActiveValue::set(receipt.map(|r| r.purchase_order_line_id)),
                received_quantity: ActiveValue::set(receipt.map(|r| r.received_quantity)),
                ordered_unit_price: ActiveValue::set(receipt.map(|r| r.ordered_unit_price)),
                ..Default::default()
            }
            .insert(db)
            .await?;
        }
        Ok(())
    }
}
