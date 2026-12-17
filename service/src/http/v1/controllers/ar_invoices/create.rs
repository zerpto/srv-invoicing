use axum::http::{HeaderMap, StatusCode};
use loco_rs::prelude::*;
use zerpto_core::{
    http::{idempotency::IdempotencyKey, problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::respond::respond;
use crate::{
    http::{
        v1::{controllers::Access, requests::ar_invoices::CreateInvoiceRequest},
        IdKind,
    },
    models::ar_invoices::Model,
};

/// `POST /v1/ar/invoices`: create a draft. With an `Idempotency-Key`, a retry
/// returns the same invoice.
///
/// # Errors
///
/// `400` for a malformed body, `401`, `403`, `409` for a conflict with a stored invoice, `422` for a
/// refused field or line, `503 dependency_unavailable` when a peer cannot answer.
#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<CreateInvoiceRequest>,
) -> ApiResult {
    let tenant_id = Access::ArManage.require(&session, &ctx).await?;
    let new = body.into_domain()?;

    let key = IdempotencyKey::from_headers(&headers, "ar-invoices", &tenant_id.to_string())?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(&ctx).await? {
            if let Some(id) = IdKind::ArInvoice.ids().parse(&id) {
                if let Some(invoice) = Model::find_for_tenant(&ctx.db, tenant_id, id).await? {
                    return respond(&ctx, StatusCode::CREATED, invoice).await;
                }
            }
        }
    }

    // The peers are asked before the transaction opens.
    let checked = new.check(&ctx, tenant_id).await?;
    let invoice = Model::create(&ctx.db, tenant_id, &checked).await??;
    if let Some(key) = &key {
        key.remember(&ctx, &IdKind::ArInvoice.ids().encode(&invoice.id))
            .await?;
    }
    respond(&ctx, StatusCode::CREATED, invoice).await
}
