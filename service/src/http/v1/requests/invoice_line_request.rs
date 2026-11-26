use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::{
    helpers::{non_blank, parse_amount},
    http::{envelope::ErrorDetail, problem::Problem},
};

use crate::models::invoice_lines::NewLine;

/// A line of an invoice or bill (`InvoiceLineInput` in the API contract).
/// `receipt_line_id` is for bill lines and is ignored on invoices.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct InvoiceLineRequest {
    pub item_id: Option<String>,
    /// Bills only: the goods receipt line billed (`grl-`).
    pub receipt_line_id: Option<String>,
    #[validate(custom(function = "crate::http::v1::requests::rules::description"))]
    pub description: String,
    #[validate(custom(function = "crate::http::v1::requests::rules::quantity"))]
    pub quantity: String,
    #[validate(custom(function = "zerpto_core::validation::rules::amount"))]
    pub unit_price: String,
    pub tax_rate_id: Option<String>,
    /// Defaults to the item's account (sales on invoices, purchase on bills),
    /// and on a bill line for a receipt then to the ordered line's account.
    pub account_id: Option<String>,
}

impl InvoiceLineRequest {
    /// The checked line as the model takes it.
    ///
    /// # Errors
    ///
    /// `422` for a number that does not parse.
    pub fn into_domain(self) -> Result<NewLine, Problem> {
        let number = |text: &str, field: &str| {
            parse_amount(text).ok_or_else(|| {
                Problem::validation(vec![ErrorDetail {
                    field: Some(field.to_string()),
                    message: "Must be a number with at most two decimals.".to_string(),
                }])
            })
        };
        Ok(NewLine {
            quantity: number(&self.quantity, "lines.quantity")?,
            unit_price: number(&self.unit_price, "lines.unit_price")?,
            item_id: non_blank(self.item_id),
            receipt_line_id: non_blank(self.receipt_line_id),
            tax_rate_id: non_blank(self.tax_rate_id),
            account_id: non_blank(self.account_id),
            description: self.description.trim().to_string(),
        })
    }

    /// Every line of a body.
    ///
    /// # Errors
    ///
    /// As [`InvoiceLineRequest::into_domain`].
    pub fn all_into_domain(lines: Vec<Self>) -> Result<Vec<NewLine>, Problem> {
        lines.into_iter().map(Self::into_domain).collect()
    }
}
