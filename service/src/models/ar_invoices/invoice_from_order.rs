use std::collections::BTreeSet;

use chrono::{Duration, NaiveDate};
use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{
    check_customer_id::check_customer_id, price_deliveries::price_deliveries, CheckedInvoice,
    InvoiceError, Model,
};
use crate::{
    grpc::peers,
    models::invoice_lines::{LineError, LineSide},
};

/// A draft invoice to make from a sales order's posted deliveries
/// (`POST /v1/sales/orders/{id}/invoice`), already checked for shape.
#[derive(Debug)]
pub struct InvoiceFromOrder {
    pub sales_order_id: Uuid,
    /// Defaults to the tenant's today.
    pub invoice_date: Option<NaiveDate>,
    /// Defaults from the customer's payment terms.
    pub due_date: Option<NaiveDate>,
    /// The deliveries to invoice, without duplicates; empty for every posted
    /// delivery of the order.
    pub delivery_ids: Vec<Uuid>,
}

impl InvoiceFromOrder {
    /// Asks order for the sales order and fulfillment for its delivery lines, leaves out the
    /// delivery lines an invoice already holds, and checks the order's currency and customer as a
    /// new invoice's.
    ///
    /// Calls peers, so never run it inside a database transaction; the delivery lines are claimed
    /// again, under a lock, when the invoice is stored.
    ///
    /// # Errors
    ///
    /// `404` for an order the tenant does not have, `409
    /// order_not_invoiceable` or `delivery_already_invoiced`, `422
    /// nothing_to_invoice`, `unknown_delivery`, `delivery_not_posted`,
    /// `unknown_customer`, `customer_archived` or `currency_mismatch`, `503`
    /// when a peer cannot answer.
    pub async fn check(self, ctx: &AppContext, tenant_id: Uuid) -> Result<CheckedInvoice, Problem> {
        let order = peers::sales_order(ctx, tenant_id, self.sales_order_id)
            .await?
            .ok_or_else(|| Problem::not_found("No such sales order."))?;
        if !order.invoiceable {
            return Err(InvoiceError::OrderNotInvoiceable.into());
        }

        let delivered =
            peers::delivery_lines(ctx, tenant_id, order.sales_order_id, &self.delivery_ids).await?;
        for delivery_id in &self.delivery_ids {
            let mut lines = delivered
                .iter()
                .filter(|l| l.delivery_id == *delivery_id)
                .peekable();
            if lines.peek().is_none() {
                return Err(InvoiceError::UnknownDelivery.into());
            }
            if lines.any(|line| !line.posted) {
                return Err(InvoiceError::DeliveryNotPosted.into());
            }
        }
        // Without ids fulfillment answers posted deliveries only; a draft
        // line is never invoiced either way.
        let delivered: Vec<_> = delivered.into_iter().filter(|l| l.posted).collect();

        let line_ids: Vec<Uuid> = delivered
            .iter()
            .map(|l| l.line_id)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let held = Model::held_delivery_lines(&ctx.db, tenant_id, &line_ids).await?;
        for delivery_id in &self.delivery_ids {
            if delivered
                .iter()
                .filter(|l| l.delivery_id == *delivery_id)
                .all(|l| held.contains(&l.line_id))
            {
                return Err(InvoiceError::DeliveryAlreadyInvoiced.into());
            }
        }
        let to_invoice: Vec<_> = delivered
            .into_iter()
            .filter(|l| !held.contains(&l.line_id))
            .collect();
        if to_invoice.is_empty() {
            return Err(InvoiceError::NothingToInvoice.into());
        }

        let tenant = peers::tenant(ctx, tenant_id).await?;
        if order.currency != tenant.base_currency {
            return Err(LineError::CurrencyMismatch(LineSide::Sales).into());
        }
        let terms = check_customer_id(ctx, tenant_id, order.customer_id).await?;
        let priced = price_deliveries(&order, &to_invoice)?;
        let invoice_date = self.invoice_date.unwrap_or_else(|| tenant.today());
        let due_date = self
            .due_date
            .unwrap_or_else(|| invoice_date + Duration::days(i64::from(terms)));
        Ok(CheckedInvoice {
            customer_id: order.customer_id,
            invoice_date,
            due_date,
            currency: order.currency,
            notes: None,
            priced,
        })
    }
}
