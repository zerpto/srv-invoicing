//! The `ap_invoice_lines` table.
//!
//! Lines are written and read through their bill. A line for a goods receipt line keeps a snapshot
//! of the receipt and the order (`received_quantity`, `ordered_unit_price`), and claims the receipt
//! line through `active_receipt_line_id` while the bill is not void.

mod active_model_behavior;

pub use super::_entities::ap_invoice_lines::{ActiveModel, Column, Entity, Model};
