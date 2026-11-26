use zerpto_core::http::problem::Problem;

use crate::models::{
    ap_invoices::BillError,
    invoice_lines::{LineError, LineSide},
};

impl From<BillError> for Problem {
    fn from(err: BillError) -> Self {
        match err {
            BillError::UnknownVendor => {
                Self::unprocessable("unknown_vendor", "This vendor does not exist.")
                    .field("vendor_id")
            }
            BillError::UnknownReceipt => {
                Self::unprocessable("unknown_receipt", "A receipt does not exist.").field("lines")
            }
            BillError::UnknownDocument => {
                Self::unprocessable("unknown_document", "This invoice file does not exist.")
                    .field("document_id")
            }
            BillError::ReceiptNotPosted => {
                Self::conflict("receipt_not_posted", "Only a posted receipt can be billed.")
                    .field("lines")
            }
            BillError::ReceiptAlreadyBilled => Self::conflict(
                "receipt_already_billed",
                "Another bill already covers this receipt.",
            )
            .field("lines"),
            BillError::VendorMismatch => Self::unprocessable(
                "vendor_mismatch",
                "A receipt belongs to an order of another vendor.",
            )
            .field("lines"),
            BillError::DocumentAlreadyUsed => Self::conflict(
                "document_already_used",
                "Another bill is already backed by this file.",
            )
            .field("document_id"),
            BillError::NotEditable => {
                Self::conflict("invoice_not_editable", "Only a draft bill can be edited.")
            }
            BillError::BeingPosted => Self::conflict(
                "invoice_not_editable",
                "This bill is being posted and can no longer be edited. Post it again to finish.",
            ),
            BillError::NotDraft => {
                Self::conflict("invoice_not_draft", "Only a draft bill can be posted.")
            }
            BillError::NotPosted => {
                Self::conflict("invoice_not_posted", "Only a posted bill can be voided.")
            }
            BillError::PaymentAllocated => Self::conflict(
                "payment_allocated",
                "A payment has been applied to this bill.",
            ),
            BillError::ThreeWayMismatch => Self::unprocessable(
                "three_way_mismatch",
                "A line bills more than was received, or at another price than ordered.",
            ),
            BillError::PeriodClosed => {
                Self::unprocessable("period_closed", "The period of the date to book is closed.")
            }
            BillError::UnknownAccount => LineError::UnknownAccount(LineSide::Purchase).into(),
            BillError::CurrencyMismatch => LineError::CurrencyMismatch(LineSide::Purchase).into(),
            BillError::PayableAccountMissing => Self::unprocessable(
                "payable_account_missing",
                "The chart of accounts has no active Accounts Payable account (2-1100) that accepts postings.",
            ),
            BillError::AdvanceAccountMissing => Self::unprocessable(
                "advance_account_missing",
                "The chart of accounts has no active Vendor Advances account (1-1800) that accepts postings.",
            ),
            BillError::Changed => Self::conflict(
                "invoice_changed",
                "The bill changed while it was being posted. Try again.",
            ),
            BillError::PostingConflict => Self::conflict(
                "posting_conflict",
                "The ledger already holds another entry for this bill.",
            ),
        }
    }
}
