use std::collections::HashMap;

use loco_rs::prelude::*;

use super::{Detail, MatchStatus, Model};
use crate::models::ap_invoice_lines::{Column, Entity as Lines, Model as Line};

impl Model {
    /// Loads the lines of each of the tenant's bills, in the order given.
    /// Reads this service's tables only: the receipts and the match come from
    /// the lines' snapshots.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn details<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        bills: Vec<Self>,
    ) -> ModelResult<Vec<Detail>> {
        if bills.is_empty() {
            return Ok(Vec::new());
        }
        let bill_ids: Vec<Uuid> = bills.iter().map(|b| b.id).collect();
        let stored = Lines::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::ApInvoiceId.is_in(bill_ids))
            .order_by_asc(Column::ApInvoiceId)
            .order_by_asc(Column::Position)
            .all(db)
            .await?;
        let mut lines: HashMap<Uuid, Vec<Line>> = HashMap::new();
        for line in stored {
            lines.entry(line.ap_invoice_id).or_default().push(line);
        }
        Ok(bills
            .into_iter()
            .map(|bill| {
                let lines = lines.remove(&bill.id).unwrap_or_default();
                let mut receipt_ids = Vec::new();
                for receipt_id in lines.iter().filter_map(|l| l.goods_receipt_id) {
                    if !receipt_ids.contains(&receipt_id) {
                        receipt_ids.push(receipt_id);
                    }
                }
                Detail {
                    match_status: MatchStatus::of(&lines),
                    receipt_ids,
                    lines,
                    bill,
                }
            })
            .collect())
    }

    /// [`Model::details`] of one bill.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn detail<C: ConnectionTrait>(db: &C, bill: Self) -> ModelResult<Detail> {
        Self::details(db, bill.tenant_id, vec![bill])
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| ModelError::msg("the bill was not stored"))
    }
}
