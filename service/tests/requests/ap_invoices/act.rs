use loco_rs::TestServer;
use serde_json::Value;

use crate::requests::support::call;

/// Posts the action `name` (`confirm` or `void`) on a bill.
pub async fn act(request: &TestServer, token: &str, bill: &Value, name: &str) -> (u16, Value) {
    let path = format!("/v1/ap/invoices/{}/{name}", bill["id"].as_str().unwrap());
    call(request, "POST", &path, token, None, None).await
}
