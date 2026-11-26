use serde_json::{json, Value};

use crate::requests::support::Fixture;

/// A bill of `Vendor` for `quantity` of the receipt line `line` at `price`.
pub fn receipt_bill(line: Fixture, quantity: &str, price: &str) -> Value {
    json!({
        "vendor_id": Fixture::Vendor.id(),
        "invoice_date": "2026-10-19",
        "currency": "IDR",
        "lines": [{
            "receipt_line_id": line.id(),
            "description": "Kertas A4 80 gsm",
            "quantity": quantity,
            "unit_price": price,
        }],
    })
}
