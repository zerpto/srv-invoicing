use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::helpers::format_amount;

use crate::{http::IdKind, models::ar_invoice_lines};

/// A line of a customer invoice (`invl-`) (`ArInvoiceLine` in the API contract).
///
/// A line made from a sales order's posted delivery carries its source; the four source fields are
/// null on a line entered by hand.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct ArInvoiceLine {
    pub id: String,
    pub item_id: Option<String>,
    /// Bills only: always null on an invoice.
    pub receipt_line_id: Option<String>,
    /// The sales order (`so-`) the line was invoiced from.
    pub sales_order_id: Option<String>,
    /// The sales order line (`sol-`) that gave its item, description, price
    /// and account.
    pub sales_order_line_id: Option<String>,
    /// The posted delivery (`dn-`) the line bills.
    pub delivery_id: Option<String>,
    /// The delivery line (`dnl-`) the line bills; its quantity caps the line's.
    pub delivery_line_id: Option<String>,
    pub description: String,
    pub quantity: String,
    pub unit_price: String,
    /// There are no tax rates yet: always null.
    pub tax_rate_id: Option<String>,
    pub account_id: String,
    pub line_subtotal: String,
    pub line_tax: String,
    pub line_total: String,
}

impl From<ar_invoice_lines::Model> for ArInvoiceLine {
    fn from(line: ar_invoice_lines::Model) -> Self {
        Self {
            id: IdKind::ArInvoiceLine.ids().encode(&line.id),
            item_id: line.item_id.map(|id| IdKind::Item.ids().encode(&id)),
            receipt_line_id: None,
            sales_order_id: line
                .sales_order_id
                .map(|id| IdKind::SalesOrder.ids().encode(&id)),
            sales_order_line_id: line
                .sales_order_line_id
                .map(|id| IdKind::SalesOrderLine.ids().encode(&id)),
            delivery_id: line
                .delivery_id
                .map(|id| IdKind::Delivery.ids().encode(&id)),
            delivery_line_id: line
                .delivery_line_id
                .map(|id| IdKind::DeliveryLine.ids().encode(&id)),
            description: line.description,
            quantity: format_amount(&line.quantity),
            unit_price: format_amount(&line.unit_price),
            tax_rate_id: None,
            account_id: IdKind::Account.ids().encode(&line.account_id),
            line_subtotal: format_amount(&line.line_subtotal),
            line_tax: format_amount(&line.line_tax),
            line_total: format_amount(&line.line_total),
        }
    }
}
