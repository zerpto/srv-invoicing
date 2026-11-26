use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use crate::{http::IdKind, models::ar_invoices::Model};

/// The tenant's invoice with this API id.
///
/// # Errors
///
/// `404 not_found` when the tenant has no such invoice.
pub(super) async fn find(ctx: &AppContext, tenant_id: Uuid, id: &str) -> Result<Model, Problem> {
    let not_found = || Problem::not_found("No such invoice.");
    let id = IdKind::ArInvoice.ids().parse(id).ok_or_else(not_found)?;
    Model::find_for_tenant(&ctx.db, tenant_id, id)
        .await?
        .ok_or_else(not_found)
}
