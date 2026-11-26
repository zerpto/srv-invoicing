use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::{helpers::non_blank, http::problem::Problem};

use crate::{
    http::v1::requests::{parse_date::parse_date, InvoiceLineRequest},
    models::ap_invoices::NewBill,
};

/// `POST /v1/ap/invoices` (`ApInvoiceInput`).
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateBillRequest {
    pub vendor_id: String,
    /// The vendor's own invoice number.
    pub vendor_invoice_number: Option<String>,
    #[validate(custom(function = "zerpto_core::validation::rules::date"))]
    pub invoice_date: String,
    /// Defaults from the vendor's payment terms.
    #[validate(custom(function = "crate::http::v1::requests::rules::optional_date"))]
    pub due_date: Option<String>,
    #[validate(custom(function = "crate::http::v1::requests::rules::currency"))]
    pub currency: String,
    pub notes: Option<String>,
    /// Apply the unapplied down payments of the related orders when the bill
    /// is posted.
    pub apply_down_payments: Option<bool>,
    /// An uploaded vendor invoice file (`doc-`).
    pub document_id: Option<String>,
    #[validate(length(min = 1, message = "A bill needs at least one line."), nested)]
    pub lines: Vec<InvoiceLineRequest>,
}

impl CreateBillRequest {
    /// The checked body as the model takes it.
    ///
    /// # Errors
    ///
    /// `422` for a value that does not parse.
    pub fn into_domain(self) -> Result<NewBill, Problem> {
        Ok(NewBill {
            vendor_id: self.vendor_id.trim().to_string(),
            vendor_invoice_number: non_blank(self.vendor_invoice_number),
            invoice_date: parse_date(&self.invoice_date, "invoice_date")?,
            due_date: non_blank(self.due_date)
                .map(|date| parse_date(&date, "due_date"))
                .transpose()?,
            currency: self.currency.trim().to_uppercase(),
            notes: non_blank(self.notes),
            apply_down_payments: self.apply_down_payments.unwrap_or(false),
            document_id: non_blank(self.document_id),
            lines: InvoiceLineRequest::all_into_domain(self.lines)?,
        })
    }
}
