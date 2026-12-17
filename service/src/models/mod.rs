//! This service's models.
//!
//! Every table has a single `id` primary key, a `UUIDv7` generated in
//! `ActiveModelBehavior::before_save`; the pattern is in `zerpto_core::events::outbox` (`entity.rs`
//! and `model.rs`). Other services' records (customers, vendors, items, accounts, journal entries,
//! receipts, purchase orders) are plain UUID columns, checked over gRPC (`grpc::peers`).

pub mod _entities;
pub mod ap_invoice_lines;
pub mod ap_invoices;
pub mod ar_invoice_lines;
pub mod ar_invoices;
pub mod customer_prepayments;
mod freeze;
pub mod invoice_documents;
pub mod invoice_lines;
pub mod payment_allocations;
mod sort;
mod sort_field;
mod status;

pub use freeze::Freeze;
pub use sort::Sort;
pub use sort_field::SortField;
pub use status::Status;
