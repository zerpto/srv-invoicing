use axum::http::{StatusCode, Uri};
use loco_rs::prelude::*;
use zerpto_core::{
    helpers::json,
    http::{
        envelope::{PageListMeta, PagePagination},
        paging::Paging,
        problem::ApiResult,
        session::CurrentSession,
    },
};

use crate::{
    http::v1::{controllers::Access, requests::ap_invoices::ListQuery, response::ApInvoice},
    models::ap_invoices::Model,
};

/// `GET /v1/ap/invoices`: newest first, with lines. Reads this service only.
///
/// # Errors
///
/// `400` for an unknown `status` or `sort`, or a malformed date or time; `401`.
#[debug_handler]
pub async fn list(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    uri: Uri,
    Query(query): Query<ListQuery>,
    Query(paging): Query<Paging>,
) -> ApiResult {
    let tenant_id = Access::ApRead.require(&session, &ctx).await?;
    let pagination = paging.resolve()?;
    let (filter, sort) = query.into_domain()?;
    let page = Model::list_for_tenant(&ctx.db, tenant_id, &filter, sort, &pagination).await?;
    let bills: Vec<ApInvoice> = Model::details(&ctx.db, tenant_id, page.page)
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    Ok(json(
        StatusCode::OK,
        bills,
        PageListMeta {
            pagination: PagePagination::new(&page.meta, &uri),
        },
    ))
}
