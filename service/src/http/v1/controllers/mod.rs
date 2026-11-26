//! `/v1` route handlers: parse, call a model method, render.

mod access;
pub mod ap_invoices;
pub mod ar_invoices;
mod problems;

pub use access::Access;
