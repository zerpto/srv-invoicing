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
    http::v1::{controllers::Access, requests::ar_invoices::ListQuery, response::ArInvoice},
    models::ar_invoices::Model,
};

/// `GET /v1/ar/invoices`: newest first, with lines. Reads this service only.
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
    let tenant_id = Access::ArRead.require(&session, &ctx).await?;
    let pagination = paging.resolve()?;
    let (filter, sort) = query.into_domain()?;
    let page = Model::list_for_tenant(&ctx.db, tenant_id, &filter, sort, &pagination).await?;
    let invoices: Vec<ArInvoice> = Model::details(&ctx.db, tenant_id, page.page)
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    Ok(json(
        StatusCode::OK,
        invoices,
        PageListMeta {
            pagination: PagePagination::new(&page.meta, &uri),
        },
    ))
}
