use std::collections::BTreeMap;

use sea_orm::prelude::Decimal;
use serde::Deserialize;
use uuid::Uuid;
use zerpto_core::{events::envelope::EventEnvelope, helpers::parse_amount};

use super::{payment_data::PaymentData, payment_line::PaymentLine};
use crate::models::payment_allocations::{Allocation, DocumentChange, DocumentKind, Movement};

/// A payment event as this service applies it.
pub(super) struct PaymentEvent {
    /// Invoices for a customer's payment, bills for a vendor's.
    pub kind: DocumentKind,
    /// One entry per invoice or bill named.
    pub changes: Vec<DocumentChange>,
    /// Money of a customer payment no invoice took: tenant, payment, customer
    /// and amount.
    pub prepayment: Option<(Uuid, Uuid, Uuid, Decimal)>,
}

impl PaymentEvent {
    /// Reads the envelope. `None` when it can never be applied (another event,
    /// or no readable ids), so it must not be redelivered. An allocation that
    /// cannot be read is left out.
    pub(super) fn read(event: &EventEnvelope) -> Option<Self> {
        let data = match PaymentData::deserialize(&event.data) {
            Ok(data) => data,
            Err(err) => {
                tracing::error!(event_id = %event.id, event_type = %event.event_type, error = %err, "payment event has no readable data; dropped");
                return None;
            }
        };
        let movement = match event.event_type.as_str() {
            "customer_payment.posted" | "vendor_payment.posted" => Movement::Allocated,
            "vendor_payment.allocated" if data.cause.as_deref() == Some("down_payment") => {
                Movement::DownPaymentAllocated
            }
            "vendor_payment.allocated" => Movement::Allocated,
            "vendor_payment.allocation_removed" => Movement::Removed,
            "vendor_payment.voided" => Movement::Voided,
            _ => return None,
        };
        let (kind, party) = if event.event_type == "customer_payment.posted" {
            (DocumentKind::ArInvoice, data.customer_id.as_deref())
        } else {
            (DocumentKind::ApInvoice, data.vendor_id.as_deref())
        };
        let uuid = |value: Option<&str>| value.and_then(|v| Uuid::parse_str(v).ok());
        let tenant = data.tenant_id.as_deref().or(event.tenant_id.as_deref());
        let (Some(tenant_id), Some(payment_id), Some(party_id), Some(currency)) = (
            uuid(tenant),
            uuid(data.payment_id.as_deref()),
            uuid(party),
            data.currency.clone(),
        ) else {
            tracing::error!(event_id = %event.id, event_type = %event.event_type, "payment event lacks its ids or currency; dropped");
            return None;
        };

        let mut documents: BTreeMap<Uuid, Vec<Allocation>> = BTreeMap::new();
        for line in &data.allocations {
            match allocation(line) {
                Some((document_id, allocation)) => {
                    documents.entry(document_id).or_default().push(allocation);
                }
                None => {
                    tracing::error!(event_id = %event.id, "payment event has an unreadable allocation; left out");
                }
            }
        }
        let actor_id = event.data.get("actor_id").cloned();
        let changes = documents
            .into_iter()
            .map(|(document_id, allocations)| DocumentChange {
                tenant_id,
                document_id,
                payment_id,
                party_id,
                currency: currency.clone(),
                movement,
                actor_id: actor_id.clone(),
                allocations,
            })
            .collect();
        let prepayment = if kind == DocumentKind::ArInvoice {
            data.unallocated_amount
                .as_deref()
                .and_then(parse_amount)
                .filter(|amount| !amount.is_zero())
                .map(|amount| (tenant_id, payment_id, party_id, amount))
        } else {
            None
        };
        Some(Self {
            kind,
            changes,
            prepayment,
        })
    }
}

fn allocation(line: &PaymentLine) -> Option<(Uuid, Allocation)> {
    let uuid = |value: Option<&str>| value.and_then(|v| Uuid::parse_str(v).ok());
    Some((
        uuid(line.invoice_id.as_deref())?,
        Allocation {
            id: uuid(line.allocation_id.as_deref())?,
            amount: parse_amount(line.amount.as_deref()?).filter(|amount| !amount.is_zero())?,
        },
    ))
}
