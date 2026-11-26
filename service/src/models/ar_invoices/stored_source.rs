use crate::models::{ar_invoice_lines, invoice_lines::DeliverySource};

/// The delivery a stored line was made from; `None` for a line entered by
/// hand.
pub(super) fn stored_source(line: &ar_invoice_lines::Model) -> Option<DeliverySource> {
    Some(DeliverySource {
        sales_order_id: line.sales_order_id?,
        sales_order_line_id: line.sales_order_line_id?,
        delivery_id: line.delivery_id?,
        delivery_line_id: line.delivery_line_id?,
        delivered_quantity: line.delivered_quantity?,
    })
}
