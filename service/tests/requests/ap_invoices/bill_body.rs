use serde_json::{json, Value};

use crate::requests::support::Fixture;

/// The monolith's bill: a month's rent and 2 litres of ink from the usual
/// vendor, 15500001.00 in all.
pub fn bill_body() -> Value {
    json!({
        "vendor_id": Fixture::Vendor.id(),
        "vendor_invoice_number": "KW/2026/11/044",
        "invoice_date": "2026-11-01",
        "currency": "IDR",
        "notes": "Sewa kantor November 2026",
        "lines": [
            {"description": "Sewa kantor Jakarta, November 2026", "quantity": "1", "unit_price": "15000000", "account_id": Fixture::ExpenseAccount.id()},
            {"item_id": Fixture::Item.id(), "description": "Tinta printer hitam 1 L", "quantity": "2", "unit_price": "250000.50"},
        ],
    })
}
