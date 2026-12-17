use axum::http::{HeaderMap, StatusCode};
use loco_rs::prelude::*;
use zerpto_core::{
    http::{
        idempotency::IdempotencyKey,
        problem::{ApiResult, Problem},
        session::CurrentSession,
    },
    validation::ValidatedJson,
};

use super::respond::respond;
use crate::{
    http::{
        v1::{controllers::Access, requests::ar_invoices::InvoiceFromOrderRequest},
        IdKind,
    },
    models::ar_invoices::Model,
};

/// `POST /v1/sales/orders/{id}/invoice`: a draft invoice for the order's
/// posted delivery lines no invoice holds yet. With an `Idempotency-Key`, a
/// retry returns the same invoice.
///
/// # Errors
///
/// `400` for a malformed body, `401`, `403`, `404` for an unknown order, `409`
/// (`order_not_invoiceable`, `delivery_already_invoiced`), `422` for a refused line,
/// `503 dependency_unavailable` when a peer cannot answer; nothing is created.
#[debug_handler]
pub async fn create_from_sales_order(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
    ValidatedJson(body): ValidatedJson<InvoiceFromOrderRequest>,
) -> ApiResult {
    let tenant_id = Access::ArManage.require(&session, &ctx).await?;
    let sales_order_id = IdKind::SalesOrder
        .ids()
        .parse(&id)
        .ok_or_else(|| Problem::not_found("No such sales order."))?;
    let from = body.into_domain(sales_order_id)?;

    let key = IdempotencyKey::from_headers(
        &headers,
        &format!("sales-order-invoice:{sales_order_id}"),
        &tenant_id.to_string(),
    )?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(&ctx).await? {
            if let Some(id) = IdKind::ArInvoice.ids().parse(&id) {
                if let Some(invoice) = Model::find_for_tenant(&ctx.db, tenant_id, id).await? {
                    return respond(&ctx, StatusCode::CREATED, invoice).await;
                }
            }
        }
    }

    // The peers are asked before the transaction opens; the delivery lines
    // are claimed again inside it.
    let checked = from.check(&ctx, tenant_id).await?;
    let invoice = Model::create(&ctx.db, tenant_id, &checked).await??;
    if let Some(key) = &key {
        key.remember(&ctx, &IdKind::ArInvoice.ids().encode(&invoice.id))
            .await?;
    }
    respond(&ctx, StatusCode::CREATED, invoice).await
}
