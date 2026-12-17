//! Money customers paid that no invoice took (table `customer_prepayments`), as
//! `customer_payment.posted` told it.
//!
//! Payment owns the money; this is what the customer's balance (`GetCustomerBalance`) takes off
//! what is owed.

mod active_model_behavior;
mod record;
mod unapplied_amount;

pub use super::_entities::customer_prepayments::{ActiveModel, Column, Entity, Model};
