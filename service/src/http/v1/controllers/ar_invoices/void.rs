use axum::http::{HeaderMap, StatusCode};
use loco_rs::prelude::*;
use zerpto_core::http::{idempotency::IdempotencyKey, problem::ApiResult, session::CurrentSession};

use super::{find::find, respond::respond};
use crate::http::v1::controllers::Access;

/// `POST /v1/ar/invoices/{id}/void`: reverse a posted invoice. Safe to
/// repeat after a `503`. With an `Idempotency-Key`, a retry returns the
/// invoice as it is.
///
/// # Errors
///
/// `401`, `403`, `404` for an unknown invoice, `409` when the invoice is not posted, `422` when it
/// cannot be voided, `503 dependency_unavailable` when a peer cannot answer (repeat the call).
#[debug_handler]
pub async fn void(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = Access::ArManage.require(&session, &ctx).await?;
    let invoice = find(&ctx, tenant_id, &id).await?;

    let key = IdempotencyKey::from_headers(
        &headers,
        &format!("ar-invoice-void:{}", invoice.id),
        &tenant_id.to_string(),
    )?;
    if let Some(key) = &key {
        if key.recall(&ctx).await?.is_some() {
            return respond(&ctx, StatusCode::OK, invoice).await;
        }
    }

    let invoice = invoice.void(&ctx).await?;
    if let Some(key) = &key {
        key.remember(&ctx, &invoice.id.to_string()).await?;
    }
    respond(&ctx, StatusCode::OK, invoice).await
}
