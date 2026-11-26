use loco_rs::TestServer;
use serde_json::Value;

use crate::requests::support::call;

/// Posts the action `name` (`confirm` or `void`) on an invoice.
pub async fn act(request: &TestServer, token: &str, invoice: &Value, name: &str) -> (u16, Value) {
    let path = format!("/v1/ar/invoices/{}/{name}", invoice["id"].as_str().unwrap());
    call(request, "POST", &path, token, None, None).await
}
