//! The `invoice_documents` table: uploaded vendor invoice files. One file
//! backs at most one bill that is not void. Uploading and reading the files
//! is not built yet; bills only point at them.

mod active_model_behavior;
mod find_for_tenant;

pub use super::_entities::invoice_documents::{ActiveModel, Column, Entity, Model};
