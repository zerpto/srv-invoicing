use axum::http::StatusCode;
use loco_rs::app::AppContext;
use zerpto_core::{
    helpers::json,
    http::{envelope::EmptyMeta, problem::ApiResult},
};

use crate::{http::v1::response::ArInvoice, models::ar_invoices::Model};

/// One invoice with its lines.
pub(super) async fn respond(ctx: &AppContext, status: StatusCode, invoice: Model) -> ApiResult {
    let detail = Model::detail(&ctx.db, invoice).await?;
    Ok(json(status, ArInvoice::from(detail), EmptyMeta::default()))
}
