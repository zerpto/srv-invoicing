use axum::http::StatusCode;
use loco_rs::app::AppContext;
use zerpto_core::{
    helpers::json,
    http::{envelope::EmptyMeta, problem::ApiResult},
};

use crate::{http::v1::response::ApInvoice, models::ap_invoices::Model};

/// One bill with its lines.
pub(super) async fn respond(ctx: &AppContext, status: StatusCode, bill: Model) -> ApiResult {
    let detail = Model::detail(&ctx.db, bill).await?;
    Ok(json(status, ApInvoice::from(detail), EmptyMeta::default()))
}
