use axum::http::{HeaderMap, StatusCode};
use loco_rs::prelude::*;
use zerpto_core::http::{idempotency::IdempotencyKey, problem::ApiResult, session::CurrentSession};

use super::{find::find, respond::respond};
use crate::http::v1::controllers::Access;

/// `POST /v1/ap/invoices/{id}/confirm`: post a draft to the ledger. Safe to
/// repeat after a `503`. With an `Idempotency-Key`, a retry returns the
/// bill as it is.
///
/// # Errors
///
/// `401`, `403`, `404` for an unknown bill, `409` when the bill is not a draft, `422` when it
/// cannot be posted, `503 dependency_unavailable` when a peer cannot answer (repeat the call).
#[debug_handler]
pub async fn confirm(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = Access::ApManage.require(&session, &ctx).await?;
    let bill = find(&ctx, tenant_id, &id).await?;

    let key = IdempotencyKey::from_headers(
        &headers,
        &format!("ap-invoice-confirm:{}", bill.id),
        &tenant_id.to_string(),
    )?;
    if let Some(key) = &key {
        if key.recall(&ctx).await?.is_some() {
            return respond(&ctx, StatusCode::OK, bill).await;
        }
    }

    let bill = bill.confirm(&ctx).await?;
    if let Some(key) = &key {
        key.remember(&ctx, &bill.id.to_string()).await?;
    }
    respond(&ctx, StatusCode::OK, bill).await
}
