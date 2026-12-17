use std::collections::{BTreeSet, HashMap, HashSet};

use loco_rs::{app::AppContext, prelude::*};
use zerpto_core::http::problem::Problem;

use super::BillError;
use crate::{
    grpc::peers,
    http::IdKind,
    models::{
        ap_invoice_lines,
        invoice_lines::{NewLine, ReceiptSnapshot},
    },
};

/// Checks the goods receipt lines the bill lines name, as the monolith's `price`: each must exist,
/// be on a posted receipt, be for an order of `vendor_id`, and not be on another bill that is not
/// void (`bill_id` is the bill being changed, which may already cover it).
///
/// Asks fulfillment and order, so never run it inside a database transaction; the unique claim on
/// `active_receipt_line_id` settles a race when the lines are stored.
///
/// Returns what each line keeps of its receipt, by receipt line id.
///
/// # Errors
///
/// `422 unknown_receipt` or `vendor_mismatch`, `409 receipt_not_posted` or
/// `receipt_already_billed`, `503` when fulfillment or order cannot answer.
pub(super) async fn check_receipts(
    ctx: &AppContext,
    tenant_id: Uuid,
    vendor_id: Uuid,
    lines: &[NewLine],
    bill_id: Option<Uuid>,
) -> Result<HashMap<Uuid, ReceiptSnapshot>, Problem> {
    let mut ids = Vec::new();
    for line in lines {
        if let Some(api_id) = &line.receipt_line_id {
            ids.push(
                IdKind::GoodsReceiptLine
                    .ids()
                    .parse(api_id)
                    .ok_or(BillError::UnknownReceipt)?,
            );
        }
    }
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let unique: Vec<Uuid> = ids
        .iter()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let received = peers::goods_receipt_lines(ctx, tenant_id, &unique).await?;
    let order_line_ids: Vec<Uuid> = received
        .values()
        .map(|r| r.purchase_order_line_id)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let ordered = peers::purchase_order_lines(ctx, tenant_id, &order_line_ids).await?;

    let mut covering = ap_invoice_lines::Entity::find()
        .filter(ap_invoice_lines::Column::TenantId.eq(tenant_id))
        .filter(ap_invoice_lines::Column::ActiveReceiptLineId.is_in(unique));
    if let Some(bill_id) = bill_id {
        covering = covering.filter(ap_invoice_lines::Column::ApInvoiceId.ne(bill_id));
    }
    let billed: HashSet<Uuid> = covering
        .all(&ctx.db)
        .await?
        .into_iter()
        .filter_map(|line| line.active_receipt_line_id)
        .collect();

    let mut snapshots = HashMap::new();
    for id in ids {
        let receipt = received.get(&id).ok_or(BillError::UnknownReceipt)?;
        if !receipt.posted {
            return Err(BillError::ReceiptNotPosted.into());
        }
        let order_line = ordered
            .get(&receipt.purchase_order_line_id)
            .ok_or(BillError::UnknownReceipt)?;
        if order_line.vendor_id != vendor_id {
            return Err(BillError::VendorMismatch.into());
        }
        if snapshots.contains_key(&id) || billed.contains(&id) {
            return Err(BillError::ReceiptAlreadyBilled.into());
        }
        snapshots.insert(
            id,
            ReceiptSnapshot {
                receipt_line_id: id,
                goods_receipt_id: receipt.goods_receipt_id,
                purchase_order_id: order_line.purchase_order_id,
                purchase_order_line_id: receipt.purchase_order_line_id,
                received_quantity: receipt.quantity,
                ordered_unit_price: order_line.unit_price,
                ordered_account_id: order_line.account_id,
            },
        );
    }
    Ok(snapshots)
}
