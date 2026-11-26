use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use validator::Validate;
use zerpto_core::{helpers::non_blank, http::problem::Problem};

use crate::{
    http::{v1::requests::parse_date::parse_date, IdKind},
    models::ar_invoices::{InvoiceError, InvoiceFromOrder},
};

/// `POST /v1/sales/orders/{id}/invoice` (`InvoiceFromSalesOrderInput`).
/// Every field is optional.
#[derive(Debug, Default, Deserialize, Serialize, Validate, TS)]
pub struct InvoiceFromOrderRequest {
    /// Defaults to the tenant's today.
    #[validate(custom(function = "crate::http::v1::requests::rules::optional_date"))]
    pub invoice_date: Option<String>,
    /// Defaults from the customer's payment terms.
    #[validate(custom(function = "crate::http::v1::requests::rules::optional_date"))]
    pub due_date: Option<String>,
    /// Posted deliveries (`dn-`) of the order to invoice; every posted
    /// delivery with lines still to invoice when left out or empty. At most
    /// 100, as fulfillment takes.
    #[validate(length(max = 100, message = "At most 100 deliveries can be invoiced at once."))]
    pub delivery_ids: Option<Vec<String>>,
}

impl InvoiceFromOrderRequest {
    /// The checked body, for the order `sales_order_id`, as the model takes
    /// it. Repeated delivery ids count once.
    ///
    /// # Errors
    ///
    /// `422` for a date that does not parse, `422 unknown_delivery` for a
    /// delivery id that is not a `dn-` id.
    pub fn into_domain(self, sales_order_id: Uuid) -> Result<InvoiceFromOrder, Problem> {
        let mut seen = BTreeSet::new();
        let mut delivery_ids = Vec::new();
        for api_id in self.delivery_ids.unwrap_or_default() {
            let id = IdKind::Delivery
                .ids()
                .parse(api_id.trim())
                .ok_or(InvoiceError::UnknownDelivery)?;
            if seen.insert(id) {
                delivery_ids.push(id);
            }
        }
        Ok(InvoiceFromOrder {
            sales_order_id,
            invoice_date: non_blank(self.invoice_date)
                .map(|date| parse_date(&date, "invoice_date"))
                .transpose()?,
            due_date: non_blank(self.due_date)
                .map(|date| parse_date(&date, "due_date"))
                .transpose()?,
            delivery_ids,
        })
    }
}
