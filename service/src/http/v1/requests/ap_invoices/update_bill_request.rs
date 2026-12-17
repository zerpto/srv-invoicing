use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::{
    helpers::non_blank,
    http::{nullable::Nullable, problem::Problem},
};

use crate::{
    http::v1::requests::{parse_date::parse_date, InvoiceLineRequest},
    models::ap_invoices::BillChanges,
};

/// `PATCH /v1/ap/invoices/{id}` (`ApInvoiceUpdate`): only the fields sent change, and only on a
/// draft.
///
/// `lines` replaces the whole list; `vendor_invoice_number`, `notes` and `document_id` are cleared
/// by sending `null`.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct UpdateBillRequest {
    pub vendor_id: Option<String>,
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub vendor_invoice_number: Nullable<String>,
    #[validate(custom(function = "zerpto_core::validation::rules::date"))]
    pub invoice_date: Option<String>,
    #[validate(custom(function = "zerpto_core::validation::rules::date"))]
    pub due_date: Option<String>,
    #[validate(custom(function = "crate::http::v1::requests::rules::currency"))]
    pub currency: Option<String>,
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub notes: Nullable<String>,
    pub apply_down_payments: Option<bool>,
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub document_id: Nullable<String>,
    #[validate(length(min = 1, message = "A bill needs at least one line."), nested)]
    pub lines: Option<Vec<InvoiceLineRequest>>,
}

impl UpdateBillRequest {
    /// The checked body as the model takes it.
    ///
    /// # Errors
    ///
    /// `422` for a value that does not parse.
    pub fn into_domain(self) -> Result<BillChanges, Problem> {
        Ok(BillChanges {
            vendor_id: self.vendor_id.map(|id| id.trim().to_string()),
            vendor_invoice_number: self.vendor_invoice_number.into_change().map(non_blank),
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
            apply_down_payments: self.apply_down_payments,
            document_id: self.document_id.into_change().map(non_blank),
            lines: self
                .lines
                .map(InvoiceLineRequest::all_into_domain)
                .transpose()?,
        })
    }
}
