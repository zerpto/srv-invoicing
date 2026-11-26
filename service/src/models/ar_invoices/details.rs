use std::collections::HashMap;

use loco_rs::prelude::*;

use super::{Detail, Model};
use crate::models::ar_invoice_lines::{Column, Entity as Lines, Model as Line};

impl Model {
    /// Loads the lines of each of the tenant's invoices, in the order given.
    /// Reads this service's tables only.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn details<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        invoices: Vec<Self>,
    ) -> ModelResult<Vec<Detail>> {
        if invoices.is_empty() {
            return Ok(Vec::new());
        }
        let invoice_ids: Vec<Uuid> = invoices.iter().map(|i| i.id).collect();
        let stored = Lines::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::ArInvoiceId.is_in(invoice_ids))
            .order_by_asc(Column::ArInvoiceId)
            .order_by_asc(Column::Position)
            .all(db)
            .await?;
        let mut lines: HashMap<Uuid, Vec<Line>> = HashMap::new();
        for line in stored {
            lines.entry(line.ar_invoice_id).or_default().push(line);
        }
        Ok(invoices
            .into_iter()
            .map(|invoice| Detail {
                lines: lines.remove(&invoice.id).unwrap_or_default(),
                invoice,
            })
            .collect())
    }

    /// [`Model::details`] of one invoice.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn detail<C: ConnectionTrait>(db: &C, invoice: Self) -> ModelResult<Detail> {
        Self::details(db, invoice.tenant_id, vec![invoice])
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| ModelError::msg("the invoice was not stored"))
    }
}
