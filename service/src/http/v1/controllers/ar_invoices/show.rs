use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::{find::find, respond::respond};
use crate::http::v1::controllers::Access;

/// `GET /v1/ar/invoices/{id}`. Reads this service only.
///
/// # Errors
///
/// `401`, `404` for an unknown invoice.
#[debug_handler]
pub async fn show(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = Access::ArRead.require(&session, &ctx).await?;
    let invoice = find(&ctx, tenant_id, &id).await?;
    respond(&ctx, StatusCode::OK, invoice).await
}
