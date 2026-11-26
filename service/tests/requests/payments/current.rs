use loco_rs::TestServer;
use serde_json::Value;

use crate::requests::support::call;

/// The status and amount due of the invoice or bill `document` as it is now.
pub async fn current(request: &TestServer, token: &str, document: &Value) -> (String, String) {
    let id = document["id"].as_str().unwrap();
    let kind = if id.starts_with("inv-") { "ar" } else { "ap" };
    let path = format!("/v1/{kind}/invoices/{id}");
    let (status, resp) = call(request, "GET", &path, token, None, None).await;
    assert_eq!(status, 200, "{resp}");
    let text = |field: &str| resp["data"][field].as_str().unwrap().to_string();
    (text("status"), text("amount_due"))
}

/// The plain UUID of a document, as the wire carries it.
pub fn wire_id(document: &Value) -> String {
    let id = document["id"].as_str().unwrap();
    id.split_once('-').unwrap().1.to_string()
}
