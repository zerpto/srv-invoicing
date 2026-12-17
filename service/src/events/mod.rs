//! What this service publishes and what it consumes from other services' events.
//!
//! The outbox and the relay are in `zerpto_core::events`; publishers here only call
//! `outbox::Model::enqueue` inside the transaction of the change.

mod amount_due_fields;
mod ap_invoice_amount_due_changed;
mod ar_invoice_amount_due_changed;
mod ar_invoice_data;
mod ar_invoice_posted;
mod ar_invoice_voided;
mod payment_data;
mod payment_event;
mod payment_event_handler;
mod payment_line;
pub mod subscriptions;

pub use ap_invoice_amount_due_changed::ap_invoice_amount_due_changed;
pub use ar_invoice_amount_due_changed::ar_invoice_amount_due_changed;
pub use ar_invoice_posted::ar_invoice_posted;
pub use ar_invoice_voided::ar_invoice_voided;
pub use payment_event_handler::PaymentEventHandler;
