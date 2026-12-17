//! Vendor bills (AP): what the tenant owes its vendors.
//!
//! Ported from the monolith's `models/ap_invoices.rs`; the vendor, items, accounts, goods receipts
//! and purchase orders are checked over gRPC, the entry is booked in accounting and down payments
//! are applied by payment.
//!
//! A line for a goods receipt line keeps a snapshot of the receipt and the
//! order line, taken when the line is written, for the three-way match and
//! the receipts a bill covers; reading a bill asks no other service.
//!
//! Posting is frozen first, as for customer invoices (`ar_invoices`): post
//! the entry, apply down payments, then mark the bill posted.

mod active_model_behavior;
mod apply;
mod apply_payment;
mod bill_changes;
mod bill_error;
mod check_document;
mod check_receipts;
mod check_vendor;
mod checked_bill;
mod checked_changes;
mod confirm;
mod create;
mod detail;
mod details;
mod down_payments;
mod editable;
mod filter;
mod find_for_tenant;
mod find_many_for_tenant;
mod finish_posting;
mod finish_void;
mod freeze;
mod journal_posting;
mod lines;
mod list_for_tenant;
mod lock;
mod match_status;
mod new_bill;
mod next_number;
mod receipt_claimed;
mod release;
mod store_lines;
mod stored_lines;
mod void;
mod with_line;

pub use super::_entities::ap_invoices::{ActiveModel, Column, Entity, Model};
pub use bill_changes::BillChanges;
pub use bill_error::BillError;
pub use checked_bill::CheckedBill;
pub use checked_changes::CheckedChanges;
pub use detail::Detail;
pub use filter::Filter;
pub use match_status::MatchStatus;
pub use new_bill::NewBill;
