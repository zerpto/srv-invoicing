use loco_rs::TestServer;
use serde_json::Value;

use crate::requests::support::{call, Fixture};

/// Asks for an invoice of the sales order `order` (`POST
/// /v1/sales/orders/{id}/invoice`) with `body`.
pub async fn invoice_order(
    request: &TestServer,
    token: &str,
    order: Fixture,
    body: Value,
) -> (u16, Value) {
    let path = format!("/v1/sales/orders/{}/invoice", order.id());
    call(request, "POST", &path, token, Some(body), None).await
}
