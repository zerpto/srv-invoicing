use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::{
    http::{problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::{find::find, respond::respond};
use crate::http::v1::{controllers::Access, requests::ar_invoices::UpdateInvoiceRequest};

/// `PATCH /v1/ar/invoices/{id}`: change a draft.
///
/// # Errors
///
/// `400` for a malformed body, `401`, `403`, `404` for an unknown invoice, `409` when the invoice is
/// not a draft, `422` for a refused field or line, `503 dependency_unavailable` when a peer cannot
/// answer.
#[debug_handler]
pub async fn update(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    ValidatedJson(body): ValidatedJson<UpdateInvoiceRequest>,
) -> ApiResult {
    let tenant_id = Access::ArManage.require(&session, &ctx).await?;
    let changes = body.into_domain()?;
    let invoice = find(&ctx, tenant_id, &id).await?;
    // Refuse before asking any peer; `apply` checks again under the row lock.
    invoice.editable()?;
    let checked = changes.check(&ctx, &invoice).await?;
    let invoice = invoice.apply(&ctx.db, checked).await??;
    respond(&ctx, StatusCode::OK, invoice).await
}
