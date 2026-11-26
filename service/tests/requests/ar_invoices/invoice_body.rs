use serde_json::{json, Value};

use crate::requests::support::Fixture;

/// The monolith's invoice: 30 reams of paper and 2 litres of ink for the
/// usual customer, 2450001.00 in all.
pub fn invoice_body() -> Value {
    json!({
        "customer_id": Fixture::Customer.id(),
        "invoice_date": "2026-10-18",
        "currency": "IDR",
        "notes": "Pembayaran ke rekening BCA",
        "lines": [
            {"item_id": Fixture::Item.id(), "description": "Kertas A4 80 gsm (rim)", "quantity": "30", "unit_price": "65000"},
            {"description": "Tinta printer hitam 1 L", "quantity": "2", "unit_price": "250000.50", "account_id": Fixture::RevenueAccount.id()},
        ],
    })
}
