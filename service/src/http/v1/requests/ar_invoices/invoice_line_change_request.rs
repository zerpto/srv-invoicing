use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::{helpers::non_blank, http::problem::Problem};

use crate::{http::v1::requests::InvoiceLineRequest, models::ar_invoices::LineChange};

/// A line of `PATCH /v1/ar/invoices/{id}` (`ArInvoiceLineInput`): an
/// `InvoiceLineInput` with the `id` (`invl-`) of a stored line to keep, or no
/// `id` for a new line entered by hand.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct InvoiceLineChangeRequest {
    /// Existing line on this invoice to keep. Leave it out for a new line.
    pub id: Option<String>,
    pub item_id: Option<String>,
    #[validate(custom(function = "crate::http::v1::requests::rules::description"))]
    pub description: String,
    #[validate(custom(function = "crate::http::v1::requests::rules::quantity"))]
    pub quantity: String,
    #[validate(custom(function = "zerpto_core::validation::rules::amount"))]
    pub unit_price: String,
    pub tax_rate_id: Option<String>,
    /// Defaults to the item's sales account.
    pub account_id: Option<String>,
}

impl InvoiceLineChangeRequest {
    /// The checked line as the model takes it.
    ///
    /// # Errors
    ///
    /// `422` for a number that does not parse.
    pub fn into_domain(self) -> Result<LineChange, Problem> {
        let line = InvoiceLineRequest {
            item_id: self.item_id,
            receipt_line_id: None,
            description: self.description,
            quantity: self.quantity,
            unit_price: self.unit_price,
            tax_rate_id: self.tax_rate_id,
            account_id: self.account_id,
        }
        .into_domain()?;
        Ok(LineChange {
            id: non_blank(self.id).map(|id| id.trim().to_string()),
            line,
        })
    }
}
