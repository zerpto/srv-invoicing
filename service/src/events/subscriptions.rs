use std::sync::Arc;

use zerpto_core::events::consumer::Subscription;

use super::PaymentEventHandler;

/// The events this service consumes: what payment applied to invoices and
/// bills, and took back. One durable per subject, on payment's stream.
#[must_use]
pub fn subscriptions() -> Vec<Subscription> {
    [
        ("customer-payment-posted", "customer_payment.posted"),
        ("vendor-payment-posted", "vendor_payment.posted"),
        ("vendor-payment-allocated", "vendor_payment.allocated"),
        (
            "vendor-payment-allocation-removed",
            "vendor_payment.allocation_removed",
        ),
        ("vendor-payment-voided", "vendor_payment.voided"),
    ]
    .into_iter()
    .map(|(purpose, event)| Subscription {
        stream: "PAYMENT".to_string(),
        durable: format!("invoicing-{purpose}"),
        filter_subject: format!("zerpto.payment.{event}"),
        handler: Arc::new(PaymentEventHandler),
    })
    .collect()
}
