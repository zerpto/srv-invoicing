use axum::http::{HeaderMap, StatusCode};
use loco_rs::prelude::*;
use zerpto_core::http::{idempotency::IdempotencyKey, problem::ApiResult, session::CurrentSession};

use super::{find::find, respond::respond};
use crate::http::v1::controllers::Access;

/// `POST /v1/ap/invoices/{id}/void`: reverse a posted bill. Safe to
/// repeat after a `503`. With an `Idempotency-Key`, a retry returns the
/// bill as it is.
///
/// # Errors
///
/// `401`, `403`, `404` for an unknown bill, `409` when the bill is not posted, `422` when it
/// cannot be voided, `503 dependency_unavailable` when a peer cannot answer (repeat the call).
#[debug_handler]
pub async fn void(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = Access::ApManage.require(&session, &ctx).await?;
    let bill = find(&ctx, tenant_id, &id).await?;

    let key = IdempotencyKey::from_headers(
        &headers,
        &format!("ap-invoice-void:{}", bill.id),
        &tenant_id.to_string(),
    )?;
    if let Some(key) = &key {
        if key.recall(&ctx).await?.is_some() {
            return respond(&ctx, StatusCode::OK, bill).await;
        }
    }

    let bill = bill.void(&ctx).await?;
    if let Some(key) = &key {
        key.remember(&ctx, &bill.id.to_string()).await?;
    }
    respond(&ctx, StatusCode::OK, bill).await
}
