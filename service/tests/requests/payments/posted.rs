use loco_rs::TestServer;
use serde_json::{json, Value};

use crate::requests::support::{call, Fixture};

/// A posted customer invoice of `Customer` for 2000000.00.
pub async fn posted_invoice(request: &TestServer, token: &str) -> Value {
    let body = json!({
        "customer_id": Fixture::Customer.id(),
        "invoice_date": "2026-10-18",
        "currency": "IDR",
        "lines": [{"description": "Jasa pasang", "quantity": "2", "unit_price": "1000000", "account_id": Fixture::RevenueAccount.id()}],
    });
    post(request, token, "/v1/ar/invoices", body).await
}

/// A posted vendor bill of `Vendor` for 15000000.00.
pub async fn posted_bill(request: &TestServer, token: &str) -> Value {
    let body = json!({
        "vendor_id": Fixture::Vendor.id(),
        "invoice_date": "2026-11-01",
        "currency": "IDR",
        "lines": [{"description": "Sewa kantor", "quantity": "1", "unit_price": "15000000", "account_id": Fixture::ExpenseAccount.id()}],
    });
    post(request, token, "/v1/ap/invoices", body).await
}

async fn post(request: &TestServer, token: &str, path: &str, body: Value) -> Value {
    let (status, resp) = call(request, "POST", path, token, Some(body), None).await;
    assert_eq!(status, 201, "{resp}");
    let id = resp["data"]["id"].as_str().unwrap().to_string();
    let confirm = format!("{path}/{id}/confirm");
    let (status, resp) = call(request, "POST", &confirm, token, None, None).await;
    assert_eq!(status, 200, "{resp}");
    resp["data"].clone()
}
