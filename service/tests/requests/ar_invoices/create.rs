use loco_rs::TestServer;
use serde_json::Value;

use crate::requests::support::call;

/// Creates a draft invoice and returns it.
pub async fn create(request: &TestServer, token: &str, body: Value) -> Value {
    let (status, resp) = call(request, "POST", "/v1/ar/invoices", token, Some(body), None).await;
    assert_eq!(status, 201, "{resp}");
    resp["data"].clone()
}
