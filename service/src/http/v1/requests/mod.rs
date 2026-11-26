//! `/v1` request bodies and queries. Rules go on the fields; `ValidatedJson`
//! checks them before the handler runs, and `into_domain` parses the checked
//! body into what the models take.

pub mod ap_invoices;
pub mod ar_invoices;
mod id_filter;
mod invoice_line_request;
mod list_sort;
mod list_status;
mod parse_date;
pub mod rules;

pub use invoice_line_request::InvoiceLineRequest;
