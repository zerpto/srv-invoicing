use std::collections::BTreeSet;

use loco_rs::prelude::*;
use sea_orm::{DbBackend, Statement};

use super::Model;
use crate::models::invoice_lines::PricedLine;

impl Model {
    /// Takes a transaction-scoped advisory lock per sales order the lines bill (in a fixed order,
    /// so two requests cannot deadlock), so creating invoices from the same order happens one after
    /// another: the second sees what the first claimed once it commits.
    ///
    /// Nothing is locked for lines entered by hand.
    pub(super) async fn lock_sales_orders<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        lines: &[PricedLine],
    ) -> Result<(), DbErr> {
        let orders: BTreeSet<Uuid> = lines
            .iter()
            .filter_map(|line| line.delivery.as_ref().map(|d| d.sales_order_id))
            .collect();
        for order in orders {
            db.execute_raw(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "SELECT pg_advisory_xact_lock(hashtextextended($1, 0))",
                [format!("ar_invoices:sales_order:{tenant_id}:{order}").into()],
            ))
            .await?;
        }
        Ok(())
    }
}
