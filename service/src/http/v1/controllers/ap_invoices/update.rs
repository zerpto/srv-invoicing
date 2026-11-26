use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::{
    http::{problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::{find::find, respond::respond};
use crate::http::v1::{controllers::Access, requests::ap_invoices::UpdateBillRequest};

/// `PATCH /v1/ap/invoices/{id}`: change a draft.
#[debug_handler]
pub async fn update(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    ValidatedJson(body): ValidatedJson<UpdateBillRequest>,
) -> ApiResult {
    let tenant_id = Access::ApManage.require(&session, &ctx).await?;
    let changes = body.into_domain()?;
    let bill = find(&ctx, tenant_id, &id).await?;
    // Refuse before asking any peer; `apply` checks again under the row lock.
    bill.editable()?;
    let checked = changes.check(&ctx, &bill).await?;
    let bill = bill.apply(&ctx.db, checked).await??;
    respond(&ctx, StatusCode::OK, bill).await
}
