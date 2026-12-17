use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::{
    helpers::non_blank,
    http::{nullable::Nullable, problem::Problem},
};

use super::InvoiceLineChangeRequest;
use crate::{http::v1::requests::parse_date::parse_date, models::ar_invoices::InvoiceChanges};

/// `PATCH /v1/ar/invoices/{id}` (`ArInvoiceUpdate`): only the fields sent change, and only on a
/// draft.
///
/// `lines` replaces the whole list: send the `id` of each stored line to keep (a line made from a
/// delivery keeps its source only so), and no `id` for a new line. `notes` is cleared by sending
/// `null`.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct UpdateInvoiceRequest {
    pub customer_id: Option<String>,
    #[validate(custom(function = "zerpto_core::validation::rules::date"))]
    pub invoice_date: Option<String>,
    #[validate(custom(function = "zerpto_core::validation::rules::date"))]
    pub due_date: Option<String>,
    #[validate(custom(function = "crate::http::v1::requests::rules::currency"))]
    pub currency: Option<String>,
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub notes: Nullable<String>,
    #[validate(nested)]
    pub lines: Option<Vec<InvoiceLineChangeRequest>>,
}

impl UpdateInvoiceRequest {
    /// The checked body as the model takes it.
    ///
    /// # Errors
    ///
    /// `422` for a value that does not parse.
    pub fn into_domain(self) -> Result<InvoiceChanges, Problem> {
        Ok(InvoiceChanges {
            customer_id: self.customer_id.map(|id| id.trim().to_string()),
            invoice_date: self
                .invoice_date
                .map(|date| parse_date(&date, "invoice_date"))
                .transpose()?,
            due_date: self
                .due_date
                .map(|date| parse_date(&date, "due_date"))
                .transpose()?,
            currency: self.currency.map(|c| c.trim().to_uppercase()),
            notes: self.notes.into_change().map(non_blank),
            lines: self
                .lines
                .map(|lines| {
                    lines
                        .into_iter()
                        .map(InvoiceLineChangeRequest::into_domain)
                        .collect::<Result<Vec<_>, _>>()
                })
                .transpose()?,
        })
    }
}
