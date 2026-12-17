//! The `ar_invoice_lines` table.
//!
//! Lines are written and read through their invoice. A line made from a sales order's posted
//! delivery keeps its source (`sales_order_id`, `sales_order_line_id`, `delivery_id`,
//! `delivery_line_id`) and the delivered quantity, and claims the delivery line through
//! `active_delivery_line_id` while the invoice is not void.

mod active_model_behavior;

pub use super::_entities::ar_invoice_lines::{ActiveModel, Column, Entity, Model};
