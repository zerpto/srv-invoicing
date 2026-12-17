use axum::middleware::from_fn;
use loco_rs::prelude::*;
use zerpto_core::http::problem::with_request_id;

use super::controllers::{ap_invoices, ar_invoices};

/// Every `/v1` route group of this service, mounted in `App::routes` with `AppRoutes::add_routes`.
///
/// A group has one prefix, so each controller gets its own `Routes` here, with the request-id layer
/// so errors quote it.
///
/// Health checks are not here: Loco's `/_health`, `/_ping` and `/_readiness`
/// are mounted by `AppRoutes::with_default_routes()`.
pub fn routes() -> Vec<Routes> {
    vec![
        Routes::new()
            .prefix("/v1/ar/invoices")
            .add("/", get(ar_invoices::list).post(ar_invoices::create))
            .add("/{id}", get(ar_invoices::show).patch(ar_invoices::update))
            .add("/{id}/confirm", post(ar_invoices::confirm))
            .add("/{id}/void", post(ar_invoices::void))
            .layer(from_fn(with_request_id)),
        // A customer invoice made from a sales order's posted deliveries. The
        // path is order's resource; invoicing serves it.
        Routes::new()
            .prefix("/v1/sales/orders")
            .add("/{id}/invoice", post(ar_invoices::create_from_sales_order))
            .layer(from_fn(with_request_id)),
        Routes::new()
            .prefix("/v1/ap/invoices")
            .add("/", get(ap_invoices::list).post(ap_invoices::create))
            .add("/{id}", get(ap_invoices::show).patch(ap_invoices::update))
            .add("/{id}/confirm", post(ap_invoices::confirm))
            .add("/{id}/void", post(ap_invoices::void))
            .layer(from_fn(with_request_id)),
    ]
}
