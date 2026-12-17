use axum::http::{HeaderMap, StatusCode};
use loco_rs::prelude::*;
use zerpto_core::{
    http::{idempotency::IdempotencyKey, problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::respond::respond;
use crate::{
    http::{
        v1::{controllers::Access, requests::ap_invoices::CreateBillRequest},
        IdKind,
    },
    models::ap_invoices::Model,
};

/// `POST /v1/ap/invoices`: create a draft. With an `Idempotency-Key`, a retry
/// returns the same bill.
///
/// # Errors
///
/// `400` for a malformed body, `401`, `403`, `409` for a conflict with a stored bill, `422` for a
/// refused field or line, `503 dependency_unavailable` when a peer cannot answer.
#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<CreateBillRequest>,
) -> ApiResult {
    let tenant_id = Access::ApManage.require(&session, &ctx).await?;
    let new = body.into_domain()?;

    let key = IdempotencyKey::from_headers(&headers, "ap-invoices", &tenant_id.to_string())?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(&ctx).await? {
            if let Some(id) = IdKind::ApInvoice.ids().parse(&id) {
                if let Some(bill) = Model::find_for_tenant(&ctx.db, tenant_id, id).await? {
                    return respond(&ctx, StatusCode::CREATED, bill).await;
                }
            }
        }
    }

    // The peers are asked before the transaction opens.
    let checked = new.check(&ctx, tenant_id).await?;
    let bill = Model::create(&ctx.db, tenant_id, &checked).await??;
    if let Some(key) = &key {
        key.remember(&ctx, &IdKind::ApInvoice.ids().encode(&bill.id))
            .await?;
    }
    respond(&ctx, StatusCode::CREATED, bill).await
}
