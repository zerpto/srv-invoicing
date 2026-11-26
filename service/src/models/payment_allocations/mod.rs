//! What payment's events have said about the money applied to invoices and
//! bills (table `payment_allocations`).
//!
//! Delivery is at-least-once and events of one payment can arrive in any
//! order, so nothing is added to or taken from `amount_due` in place. Each
//! event marks its allocations (`Model::note`), and the document's amount due
//! is worked out again from all of them (`Model::adjustment`), under the
//! document's row lock.
//!
//! Down payments are the one case payment also answers synchronously: posting
//! a bill records their total in `down_payment_applied`
//! (`ApplyDownPayments`), so their `vendor_payment.allocated` (cause
//! `down_payment`) adds nothing, and taking one back gives it back.

mod active_model_behavior;
mod adjustment;
mod allocation;
mod amount_due;
mod document_change;
mod document_kind;
mod due_change;
mod movement;
mod note;

pub use super::_entities::payment_allocations::{ActiveModel, Column, Entity, Model};
pub use allocation::Allocation;
pub use amount_due::amount_due;
pub use document_change::DocumentChange;
pub use document_kind::DocumentKind;
pub use due_change::DueChange;
pub use movement::Movement;
