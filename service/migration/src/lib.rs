#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;

mod m20261208_000001_ar_invoices;
mod m20261208_000002_ar_invoice_lines;
mod m20261208_000003_invoice_documents;
mod m20261208_000004_ap_invoices;
mod m20261208_000005_ap_invoice_lines;
mod m20261208_000006_ar_invoice_line_sources;
mod m20261214_000007_payment_ledger;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            // Core migrations first (the transactional outbox).
            Box::new(zerpto_core::events::outbox::Migration),
            Box::new(m20261208_000001_ar_invoices::Migration),
            Box::new(m20261208_000002_ar_invoice_lines::Migration),
            Box::new(m20261208_000003_invoice_documents::Migration),
            Box::new(m20261208_000004_ap_invoices::Migration),
            Box::new(m20261208_000005_ap_invoice_lines::Migration),
            Box::new(m20261208_000006_ar_invoice_line_sources::Migration),
            Box::new(m20261214_000007_payment_ledger::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
