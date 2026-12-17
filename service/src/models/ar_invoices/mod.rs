//! Customer invoices (AR): what the tenant bills its customers.
//!
//! Ported from the monolith's `models/ar_invoices.rs`; the customer, items and accounts are checked
//! over gRPC, and the entry is booked in accounting.
//!
//! Posting calls accounting, so it cannot be one transaction. A draft is
//! first frozen (`posting_started_at`, `receivable_account_id`): it can no
//! longer be edited, and posting it again books the same entry, which
//! accounting books at most once per invoice. Only then is the invoice
//! marked posted.
//!
//! A draft can also be made from a sales order's posted deliveries
//! (`InvoiceFromOrder`): each line keeps its source and claims its delivery
//! line (`active_delivery_line_id`, unique per tenant) until the line is
//! removed or the invoice is voided. Posting and voiding record
//! `ar_invoice.posted` and `ar_invoice.voided` in the outbox in the same
//! transaction.

mod active_model_behavior;
mod apply;
mod apply_payment;
mod check_customer;
mod check_customer_id;
mod check_line_changes;
mod checked_changes;
mod checked_invoice;
mod confirm;
mod create;
mod delivery_claimed;
mod detail;
mod details;
mod editable;
mod filter;
mod find_for_tenant;
mod find_many_for_tenant;
mod finish_posting;
mod finish_void;
mod freeze;
mod held_delivery_lines;
mod invoice_changes;
mod invoice_error;
mod invoice_from_order;
mod journal_posting;
mod line_change;
mod lines;
mod list_for_tenant;
mod lock;
mod lock_sales_orders;
mod new_invoice;
mod next_number;
mod price_deliveries;
mod release;
mod store_lines;
mod stored_source;
mod unpaid_amount;
mod void;
mod with_line;

pub use super::_entities::ar_invoices::{ActiveModel, Column, Entity, Model};
pub use checked_changes::CheckedChanges;
pub use checked_invoice::CheckedInvoice;
pub use detail::Detail;
pub use filter::Filter;
pub use invoice_changes::InvoiceChanges;
pub use invoice_error::InvoiceError;
pub use invoice_from_order::InvoiceFromOrder;
pub use line_change::LineChange;
pub use new_invoice::NewInvoice;
