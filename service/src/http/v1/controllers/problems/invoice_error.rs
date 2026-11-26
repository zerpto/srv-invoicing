use zerpto_core::http::problem::Problem;

use crate::models::{
    ar_invoices::InvoiceError,
    invoice_lines::{LineError, LineSide},
};

impl From<InvoiceError> for Problem {
    fn from(err: InvoiceError) -> Self {
        match err {
            InvoiceError::UnknownCustomer => {
                Self::unprocessable("unknown_customer", "This customer does not exist.")
                    .field("customer_id")
            }
            InvoiceError::CustomerArchived => Self::unprocessable(
                "customer_archived",
                "This customer is archived and cannot take new invoices.",
            )
            .field("customer_id"),
            InvoiceError::NotEditable => {
                Self::conflict("invoice_not_editable", "Only a draft invoice can be edited.")
            }
            InvoiceError::BeingPosted => Self::conflict(
                "invoice_not_editable",
                "This invoice is being posted and can no longer be edited. Post it again to finish.",
            ),
            InvoiceError::NotPostable => {
                Self::conflict("invoice_not_postable", "Only a draft invoice can be posted.")
            }
            InvoiceError::NoLines => {
                Self::unprocessable("invoice_has_no_lines", "The invoice has no lines.")
            }
            InvoiceError::NotVoidable => {
                Self::conflict("invoice_not_voidable", "Only a posted invoice can be voided.")
            }
            InvoiceError::PaymentAllocated => Self::conflict(
                "payment_allocated",
                "A payment has been allocated to this invoice.",
            ),
            InvoiceError::PeriodClosed => {
                Self::unprocessable("period_closed", "The period of the date to book is closed.")
            }
            InvoiceError::UnknownAccount => LineError::UnknownAccount(LineSide::Sales).into(),
            InvoiceError::CurrencyMismatch => LineError::CurrencyMismatch(LineSide::Sales).into(),
            InvoiceError::ReceivableAccountMissing => Self::unprocessable(
                "receivable_account_missing",
                "The chart of accounts has no active Accounts Receivable account (1-1300) that accepts postings.",
            ),
            InvoiceError::Changed => Self::conflict(
                "invoice_changed",
                "The invoice changed while it was being posted. Try again.",
            ),
            InvoiceError::PostingConflict => Self::conflict(
                "posting_conflict",
                "The ledger already holds another entry for this invoice.",
            ),
            InvoiceError::OrderNotInvoiceable => Self::conflict(
                "order_not_invoiceable",
                "Only a confirmed sales order can be invoiced.",
            ),
            InvoiceError::NothingToInvoice => Self::unprocessable(
                "nothing_to_invoice",
                "The sales order has no posted delivery left to invoice.",
            ),
            InvoiceError::UnknownDelivery => Self::unprocessable(
                "unknown_delivery",
                "A delivery does not exist or is not a delivery of this sales order.",
            )
            .field("delivery_ids"),
            InvoiceError::DeliveryNotPosted => Self::unprocessable(
                "delivery_not_posted",
                "Only a posted delivery can be invoiced.",
            )
            .field("delivery_ids"),
            InvoiceError::DeliveryAlreadyInvoiced => Self::conflict(
                "delivery_already_invoiced",
                "A delivery is already on another customer invoice.",
            )
            .field("delivery_ids"),
            InvoiceError::UnknownInvoiceLine => Self::unprocessable(
                "unknown_invoice_line",
                "A line is not a line of this invoice.",
            )
            .field("lines"),
            InvoiceError::SourcedLineItemChanged => Self::unprocessable(
                "sourced_line_item_changed",
                "The item of a line made from a delivery cannot change.",
            )
            .field("lines"),
            InvoiceError::QuantityExceedsDelivered => Self::unprocessable(
                "quantity_exceeds_delivered",
                "A line made from a delivery cannot bill more than was delivered.",
            )
            .field("lines"),
        }
    }
}
