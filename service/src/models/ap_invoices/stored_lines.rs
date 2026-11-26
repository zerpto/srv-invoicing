use loco_rs::prelude::*;

use super::Model;
use crate::{http::IdKind, models::invoice_lines::NewLine};

impl Model {
    /// The stored lines as the client would send them, so they can be checked
    /// again against a new vendor (the monolith's `lines_as_new`). Each keeps
    /// its account as its own.
    pub(super) async fn stored_lines<C: ConnectionTrait>(
        &self,
        db: &C,
    ) -> Result<Vec<NewLine>, DbErr> {
        Ok(self
            .lines(db)
            .await?
            .into_iter()
            .map(|line| NewLine {
                item_id: line.item_id.map(|id| IdKind::Item.ids().encode(&id)),
                receipt_line_id: line
                    .receipt_line_id
                    .map(|id| IdKind::GoodsReceiptLine.ids().encode(&id)),
                tax_rate_id: None,
                account_id: Some(IdKind::Account.ids().encode(&line.account_id)),
                description: line.description,
                quantity: line.quantity,
                unit_price: line.unit_price,
            })
            .collect())
    }
}
