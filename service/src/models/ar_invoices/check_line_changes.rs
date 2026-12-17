use std::collections::{HashMap, HashSet};

use loco_rs::app::AppContext;
use zerpto_core::http::problem::Problem;

use super::{stored_source::stored_source, InvoiceError, LineChange, Model};
use crate::{
    http::IdKind,
    models::invoice_lines::{check_lines, LineSide, PricedLines},
};

/// Checks the new list of lines of a draft.
///
/// A line with an `id` keeps that stored line (its id and, for a line made from a delivery, its
/// source); a line without one is a new line entered by hand. On a line made from a delivery the
/// item cannot change and the quantity cannot rise above the delivered quantity kept when the line
/// was made. Every line is then checked with inventory and accounting as any line is. Calls peers,
/// so never run it inside a database transaction.
///
/// # Errors
///
/// `422 unknown_invoice_line`, `sourced_line_item_changed`,
/// `quantity_exceeds_delivered` and the refusals of any line, `503` when a
/// peer cannot answer.
pub(super) async fn check_line_changes(
    ctx: &AppContext,
    invoice: &Model,
    changes: Vec<LineChange>,
) -> Result<PricedLines, Problem> {
    let stored: HashMap<_, _> = invoice
        .lines(&ctx.db)
        .await?
        .into_iter()
        .map(|line| (line.id, line))
        .collect();
    let mut kept = HashSet::new();
    let mut origins = Vec::with_capacity(changes.len());
    let mut lines = Vec::with_capacity(changes.len());
    for change in changes {
        let origin = match &change.id {
            None => (None, None),
            Some(api_id) => {
                let line = IdKind::ArInvoiceLine
                    .ids()
                    .parse(api_id)
                    .and_then(|id| stored.get(&id))
                    .filter(|line| kept.insert(line.id))
                    .ok_or(InvoiceError::UnknownInvoiceLine)?;
                let source = stored_source(line);
                if let Some(source) = &source {
                    // Leaving the item out, or naming one that does not
                    // parse, changes it too.
                    let same_item = match (change.line.item_id.as_deref(), line.item_id) {
                        (None, None) => true,
                        (Some(sent), Some(stored)) => {
                            IdKind::Item.ids().parse(sent) == Some(stored)
                        }
                        _ => false,
                    };
                    if !same_item {
                        return Err(InvoiceError::SourcedLineItemChanged.into());
                    }
                    if change.line.quantity > source.delivered_quantity {
                        return Err(InvoiceError::QuantityExceedsDelivered.into());
                    }
                }
                (Some(line.id), source)
            }
        };
        origins.push(origin);
        lines.push(change.line);
    }
    let mut priced = check_lines(
        ctx,
        invoice.tenant_id,
        LineSide::Sales,
        lines,
        &HashMap::new(),
    )
    .await?;
    for (line, (id, source)) in priced.lines.iter_mut().zip(origins) {
        line.id = id;
        line.delivery = source;
    }
    Ok(priced)
}
