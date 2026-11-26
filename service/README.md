# Zerpto invoicing service

The invoicing microservice of Zerpto. It owns receivables and payables documents:
customer (AR) invoices, vendor bills (AP), AP credit notes, purchasing bills and
invoice documents, and the AR and AP aging reports. Rust on
[Loco](https://loco.rs), with everything shared across services in the
`zerpto-core` crate. Agents and contributors: read [AGENTS.md](AGENTS.md) first.

## REST contract

The API this service implements is specified in
[`contract.openapi/specs/services/invoicing.yaml`](../contract.openapi/specs/services/invoicing.yaml).
The spec is the source of truth: change it first, then the code. Implemented so
far: customer invoices (`GET`/`POST /v1/ar/invoices`, `GET`/`PATCH
/v1/ar/invoices/{id}`, `POST .../confirm`, `POST .../void`), invoices from a sales
order's posted deliveries (`POST /v1/sales/orders/{id}/invoice`; the path is
order's, Kong routes it here) and vendor bills (the same six on
`/v1/ap/invoices`), ported from the monolith. Both lists filter by what the lines come from
(`sales_order_id`, `delivery_id` on invoices; `purchase_order_id`, `goods_receipt_id` on bills; an
id of the wrong kind matches nothing). The spec's `q`, `overdue`, `status=open` and
`pending_approval`, sorting by `total`, `amount_due`, `paid_amount`, the party name or
`vendor_invoice_number`, and `meta.counts` are not built. Credit notes, bills from orders and
receipts, invoice document upload, the match view and the aging reports are not
built yet.

A delivery line is on at most one customer invoice that is not void: the
invoice line claims it in `active_delivery_line_id` (unique per tenant), a draft
included, whatever quantity the line bills. Removing the line from a draft or
voiding the invoice frees it. Creating an invoice from an order takes a
transaction-scoped advisory lock per sales order and checks the claims again
inside the transaction; the unique index is the last word. A line made from a
delivery keeps the delivered quantity it was made with: an edit may lower the
line's quantity to it but not raise it above, and may not change its item.

Posting and voiding a customer invoice publish `zerpto.invoicing.ar_invoice.posted`
and `zerpto.invoicing.ar_invoice.voided` (stream `INVOICING`, schemas in
`contract.event`) through the transactional outbox, in the transaction that
changes the status.

The gRPC server answers `zerpto.invoicing.v1` `CustomerInvoices` (`BatchGetCustomerInvoices`,
`GetCustomerBalance`) and `VendorBills` (`BatchGetVendorBills`); `OpenDocuments` of the same
package is not served yet.

`amount_due` and the status of a posted invoice or bill follow payment's events
(`customer_payment.posted`, `vendor_payment.posted`, `.allocated`, `.allocation_removed`,
`.voided`, stream `PAYMENT`). Each change publishes `ar_invoice.amount_due_changed` or
`ap_invoice.amount_due_changed`. Delivery is at-least-once and unordered, so the events are not
added up in place: every allocation is kept once (`payment_allocations`, by `allocation_id`, with
flags that only turn on) and the amount due is worked out again from all of them. A bill's down
payments are counted from the reply to `ApplyDownPayments` (`down_payment_applied`), so their
`vendor_payment.allocated` event (`cause: down_payment`) adds nothing. Events therefore need
`EVENTS_ENABLED=true` here and in payment.

## Ports

| What | Port | Setting |
|---|---|---|
| HTTP (REST `/v1`, health probes) | `4011` | `PORT` |
| gRPC (service to service) | `5011` | `GRPC_PORT` |

Every Zerpto service has its own pair, so all of them run side by side: Kong
gateway `4000`, then HTTP `400N` and gRPC `500N` for service number N (see the
table in the monorepo README). Peer services are reached through the
`*_GRPC_URL` variables, which default to the peer's gRPC port.

## Run it

```sh
docker compose up -d                       # Postgres, Redis, NATS
cargo loco start --server-and-worker       # HTTP on :4011, gRPC on :5011
curl localhost:4011/_health                # {"ok":true}
```

Health probes are Loco's built-ins: `/_ping` and `/_health` (the process is up) and
`/_readiness` (also pings Postgres, Redis and the cache; `503` when one is down).
They use Loco's plain `{"ok": bool}` body, not the `/v1` envelope.

Needs `protoc` (`brew install protobuf`). Config is in `config/*.yaml` and every
value comes from an env var, so nothing is hard-coded per machine. Put local values
in a `.env` file (copy `.env.example`); it is read at startup and real environment
variables win over it.

| Variable | Used for |
|---|---|
| `DATABASE_URL` | This service's own Postgres database |
| `JWT_SECRET` | Token check; identical in every service |
| `REDIS_URL` | Queue jobs and (production) the idempotency cache |
| `IAM_GRPC_URL` | Permission checks, and the tenant's base currency and timezone, from the IAM service |
| `PARTNER_GRPC_URL` | Customers and vendors (partner, default `:5005`) |
| `ACCOUNTING_GRPC_URL` | Accounts, control accounts and journal entries (accounting, default `:5006`) |
| `ORDER_GRPC_URL` | Purchase order lines behind billed receipts, and sales orders to invoice (order, default `:5009`) |
| `FULFILLMENT_GRPC_URL` | Goods receipt lines, and the delivery lines of a sales order (fulfillment, default `:5010`) |
| `PAYMENT_GRPC_URL` | Down payments applied when a bill is posted (payment, default `:5012`) |
| `INVENTORY_GRPC_URL` | Items (inventory, default `:5014`) |
| `EVENTS_ENABLED`, `NATS_URL` | Event streaming (off by default in development) |
| `SENTRY_DSN` | Error reporting (off when empty) |
| `WEB_APP_URL` | CORS origin of the web app |

## Service dependencies

The gRPC contracts live in `contract.proto` (crate `zerpto-proto` v0.1.3, features
`accounting`, `fulfillment`, `iam`, `inventory`, `order`, `partner`, `payment`). Peers are
reached through `IAM_GRPC_URL` and the `settings.peers` block (`PARTNER_GRPC_URL`,
`ACCOUNTING_GRPC_URL`, `ORDER_GRPC_URL`, `FULFILLMENT_GRPC_URL`, `PAYMENT_GRPC_URL`,
`INVENTORY_GRPC_URL`; clients in `src/grpc/peers/`). Every peer call fails closed with
`503` (code `dependency_unavailable`; IAM's permission check answers `iam_unavailable`
from zerpto-core) and is never made inside a database transaction. Keep both tables
current when a call is added or removed.

Status: **Wired** means this side makes or serves the call for real, **Stub** means
a placeholder stands in, **Not built** means the call is not made or served here.
"Wired" on this side says nothing about the peer: where the peer does not serve the
call yet, that is said in the row, and the endpoint answers `503` until it does.
The rows come from the REST specs, the `contract.proto` packages, peer services'
code and READMEs and the monolith; `_TBD_` stands for anything not recorded yet.
Invoicing owns the `zerpto.invoicing.v1` package (serves `CustomerInvoices` and `VendorBills`,
not `OpenDocuments`, and gRPC health), serves the twelve `/v1/ar/invoices` and `/v1/ap/invoices`
endpoints and `POST /v1/sales/orders/{id}/invoice`, publishes `ar_invoice.posted`,
`ar_invoice.voided` and `ar_invoice`/`ap_invoice.amount_due_changed`, and consumes payment's
events.

### Services that depend on this service

Who calls or listens to this service, and what they need from it.

| Service | Communication | What it needs | Status now |
| --- | --- | --- | --- |
| Fulfillment | gRPC or event (not decided) | `billing_status` and `bill_id` on goods receipts, and the receipt list filter `billing_status` (`GET /v1/purchasing/receipts`, `/{id}`): which non-void bill covers a receipt; voiding the bill makes it `unbilled` again | Not built: fulfillment returns `unbilled` |
| Fulfillment | gRPC or event (not decided) | `POST /v1/purchasing/returns/{id}/confirm`: whether the receipt is billed and, if so, a draft AP credit note for the returned value, whose id it returns as `credit_note_id` | Not built |
| Order | gRPC or event (not decided) | To learn what was billed (`billed_quantity`) on purchase orders, including a void | Not built: order returns zero |
| Order | Event `zerpto.invoicing.ar_invoice.posted` and `zerpto.invoicing.ar_invoice.voided` (stream `INVOICING`, `contract.event`) | What is invoiced of each sales order line (`invoiced_quantity`, the sales order status `invoiced`): each line's `sales_order_line_id` and quantity, taken back on a void | Published here (outbox, when `EVENTS_ENABLED`); order does not consume them yet (planned) |
| Fulfillment | Event `zerpto.invoicing.ar_invoice.posted` and `zerpto.invoicing.ar_invoice.voided` | Which delivery lines are invoiced (`delivery_id`, `delivery_line_id`) | Published here; fulfillment does not consume them yet (planned) |
| Order | _TBD_ | `POST /v1/purchasing/orders/{id}/bill` (in `order.yaml`): a draft AP bill from the order's posted, unbilled receipts. Which service serves it and calls the other is not decided; order's README lists it as its own endpoint, not built | Not built |
| Web clients (through Kong) | REST `POST /v1/sales/orders/{id}/invoice` (in `invoicing.yaml`; Kong routes the path here, ahead of order's `/v1/sales/orders` prefix) | A draft AR invoice for posted deliveries not yet invoiced | Wired here; the new-invoice screen (`../federation`) calls it. Fulfillment serves `Deliveries` |
| Order (frontend, `srv.order/federation`) | REST from the browser: `GET /v1/ar/invoices?sales_order_id=&customer_id=`, `GET /v1/ap/invoices?purchase_order_id=&vendor_id=` | The invoices or bills of an order, for its flow bar | Wired here; order's screens call it |
| Order and Fulfillment (frontends) | Links through IAM's menu (`zerpto.invoicing.invoices`, `zerpto.invoicing.bills`): `<route>/<id>`, `<route>?order=`, `?delivery=`, `?receipt=`, and `<create_route>?order=` (`&delivery=`) or `?receipt=` | To open, list and start the invoices and bills of their documents | Wired here (`../federation`) |
| Partner | gRPC `zerpto.invoicing.v1` `OpenDocuments/CountOpenInvoices`, `/CountOpenBills` (`INVOICING_GRPC_URL` on partner's side) | Whether a customer has unpaid or draft invoices, or a vendor unpaid or draft bills, before archiving it (`DELETE /v1/partner/customers/{id}`, `customer_has_open_invoices`; `DELETE /v1/partner/vendors/{id}`, `vendor_has_open_bills`) | Not built: not served here; partner skips the check while `INVOICING_GRPC_URL` is empty |
| Payment | gRPC `zerpto.invoicing.v1` `CustomerInvoices/BatchGetCustomerInvoices`, `VendorBills/BatchGetVendorBills` | The invoices and bills a payment settles (`POST /v1/ar/payments`, `/v1/ap/payments` and allocations): they exist, are posted, belong to the customer or vendor and have enough amount due | Wired: served here, payment calls them |
| Order | gRPC `zerpto.invoicing.v1` `CustomerInvoices/GetCustomerBalance` | What a customer owes, for the credit limit check before a sales order is confirmed | Served here; order does not call it yet |
| Order (planned) | Event `zerpto.invoicing.ar_invoice.amount_due_changed` and `zerpto.invoicing.ap_invoice.amount_due_changed` (stream `INVOICING`) | Paid and open amounts of the invoices and bills of its orders. Down payments applied while a bill is posted are not sent as a change | Published here (outbox, when `EVENTS_ENABLED`); no consumer yet |
| Tax (no service project yet) | gRPC or event (not decided) | Posted and voided AR invoices with PPN (tax invoices), posted AR invoices and AP bills (`GET /v1/reports/ppn`), and the bill a withholding is recorded on (`bill_not_posted`; it reduces the amount payable) | Not built: no contract |
| _TBD_ | _gRPC / event / queue job_ | _TBD_ | _Not decided yet_ |

### Services this service depends on

What this service needs from other services.

| Affected endpoint | Service needed | Communication | Reason | Status now |
| --- | --- | --- | --- | --- |
| Every `/v1` endpoint | IAM | gRPC `zerpto.iam.v1` `Authorization/Authorize` (`IAM_GRPC_URL`), through zerpto-core's `IamAuthorizer` | Permission checks (`zerpto.invoicing.ar.read`/`.manage`, `zerpto.invoicing.ap.read`/`.manage`) | Wired; IAM serves it |
| `POST` and `PATCH` of `/v1/ar/invoices` and `/v1/ap/invoices` (with `currency`); `POST /v1/ar/invoices/{id}/void`, `POST /v1/ap/invoices/{id}/void` | IAM | gRPC `zerpto.iam.v1` `Tenants/GetTenant` | The base currency (`currency_mismatch`), and the tenant's timezone for today, the date a void is booked on (and the AR void event's `voided_on`; every AR void asks now, also one without an entry) | Wired; IAM serves it but sends no `timezone` yet, so this service falls back to `Asia/Jakarta` (as the monolith's default) |
| `POST /v1/ar/invoices`; `PATCH /v1/ar/invoices/{id}` (with `customer_id`) | Partner | gRPC `zerpto.partner.v1` `Customers/GetCustomer` | `unknown_customer`, `customer_archived`; the default `due_date` from `payment_terms_days` | Wired; partner serves it |
| `POST /v1/ap/invoices`; `PATCH /v1/ap/invoices/{id}` (with `vendor_id`) | Partner | gRPC `zerpto.partner.v1` `Vendors/GetVendor` | `unknown_vendor` (an archived vendor is accepted, as in the monolith); the default `due_date` from `payment_terms_days` | Wired; partner serves it |
| `POST /v1/purchasing/bills`; `POST /v1/ap/credit-notes` | Partner | gRPC `zerpto.partner.v1` `Vendors/GetVendor` | `unknown_vendor`; the default `due_date` | Not built: the endpoints are not built |
| `GET /v1/reports/ar-aging`; `GET /v1/reports/ap-aging` | Partner | gRPC (`Vendors/GetVendor` carries a vendor's name; nothing returns a customer's name) | `party_name` of each row | Not built: no endpoint, no contract for customer names |
| `POST` and `PATCH` of `/v1/ar/invoices` and `/v1/ap/invoices` (lines with `item_id`) | Inventory | gRPC `zerpto.inventory.v1` `Items/BatchGetItems` | `unknown_item`; the item's sales (AR) or purchase (AP) account when a line names none | Wired; inventory serves it |
| `POST` and `PATCH` of `/v1/ar/invoices` and `/v1/ap/invoices` (lines with `account_id`) | Accounting | gRPC `zerpto.accounting.v1` `Accounts/BatchGetAccounts` | `unknown_account` (only the accounts lines name, as in the monolith) | Wired; accounting serves it |
| `POST /v1/ar/invoices/{id}/confirm`; `POST /v1/ap/invoices/{id}/confirm` | Accounting | gRPC `zerpto.accounting.v1` `Accounts/GetControlAccounts` | The Accounts Receivable or Payable account the entry books to (`receivable_account_missing`, `payable_account_missing`) | Wired; accounting serves it |
| `POST /v1/ar/invoices/{id}/confirm`; `POST /v1/ap/invoices/{id}/confirm` | Accounting | gRPC `zerpto.accounting.v1` `JournalEntries/PostJournalEntry` (source `AR_INVOICE` / `AP_INVOICE`, `source_id` = the invoice's UUID, at most once per source) | Book the entry and keep its `journal_entry_id`; `period_closed`, `unknown_account`, `currency_mismatch` | Wired; accounting serves it |
| `POST /v1/ar/invoices/{id}/void`; `POST /v1/ap/invoices/{id}/void` | Accounting | gRPC `zerpto.accounting.v1` `JournalEntries/ReverseJournalEntry` | Reverse the entry on the tenant's today; `period_closed` | Wired; accounting serves it |
| `DELETE /v1/ap/credit-notes/{id}/allocations/{invoice_id}`; credit note `confirm` and `void` | Accounting | gRPC `zerpto.accounting.v1` `JournalEntries` | `period_closed`; book or reverse the entry | Not built: the endpoints are not built |
| `POST /v1/ap/credit-notes/{id}/refunds` | Accounting | gRPC (no contract yet) | The cash account that received the money (`unknown_cash_account`) and the entry | Not built |
| Creating and updating invoices, bills and credit notes with `tax_rate_id` | Tax (no service project yet) | gRPC (no contract yet) | `unknown_tax_rate` and line tax. Until then every `tax_rate_id` is refused with `unknown_tax_rate`, as in the monolith | Not built |
| `POST /v1/ar/invoices/{id}/void`; `POST /v1/ap/invoices/{id}/void` | Payment | gRPC (no contract) | Refuse when a payment is allocated (`payment_allocated`). This is read from this service's own status (`partially_paid`, `paid`), which follows payment's events, so a payment recorded a moment earlier is not seen yet | Not built: no contract to ask payment directly |
| `amount_due` and `status` of every invoice and bill (`GET`, lists, gRPC reads, `void`) | Payment | Events `zerpto.payment.customer_payment.posted`, `vendor_payment.posted`, `.allocated`, `.allocation_removed`, `.voided` (stream `PAYMENT`, durables `invoicing-*`) | Apply payments to invoices and bills and take them back; keep a customer's unallocated money for `GetCustomerBalance` | Wired (when `EVENTS_ENABLED`). The `PAYMENT` stream must exist when this service starts, or the consumers stop until a restart |
| `POST /v1/ap/invoices/{id}/confirm` with `apply_down_payments` | Payment | gRPC `zerpto.payment.v1` `VendorPayments/ApplyDownPayments` (at most once per `ap_invoice_id`) | Apply the unapplied down payments of the purchase orders behind the bill's receipts; `applied_amount` comes off `amount_due` | Wired; payment serves it |
| `POST /v1/ap/invoices`; `PATCH /v1/ap/invoices/{id}` (lines with `receipt_line_id`, or a new vendor) | Fulfillment | gRPC `zerpto.fulfillment.v1` `GoodsReceipts/BatchGetGoodsReceiptLines` | The receipt line exists in the tenant (`unknown_receipt`), its receipt is posted (`receipt_not_posted`); its received quantity, receipt and order line are kept on the bill line for `receipt_ids` and the three-way match. `receipt_already_billed` is checked against this service's own bills | Wired here; fulfillment does not serve `GoodsReceipts` yet (503 until it does) |
| `POST /v1/ap/invoices`; `PATCH /v1/ap/invoices/{id}` (lines with `receipt_line_id`, or a new vendor) | Order | gRPC `zerpto.order.v1` `PurchaseOrders/BatchGetPurchaseOrderLines` | The order line behind each receipt line: its vendor (`vendor_mismatch`), ordered price (three-way match), account (the line's last fallback) and order (`apply_down_payments`) | Wired; order serves it |
| `POST /v1/purchasing/bills`; `POST /v1/purchasing/orders/{id}/bill`; `GET /v1/ap/invoices/{id}/match` | Fulfillment, Order | gRPC (contracts above) | The receipts of a bill to create, and the match view | Not built: the endpoints are not built |
| `GET /v1/ap/invoices/{id}/match`; `POST /v1/ap/invoices/{id}/confirm` | Order | gRPC (no contract yet) | The purchasing settings: quantity and price tolerances, GRNI and variance accounts. Until then the tolerance is zero, as the monolith's match | Not built |
| `POST /v1/purchasing/invoice-documents`; `GET /v1/purchasing/invoice-documents/{id}` | Relay | file storage through relay (no contract yet) | Keep the uploaded file and give a `download_url`. Bills already point at `invoice_documents` rows (`document_id`) | Not built |
| `POST /v1/sales/orders/{id}/invoice` | Order | gRPC `zerpto.order.v1` `SalesOrders/GetSalesOrder` (contract.proto, untagged after v0.1.3) | The order (404 when unknown), its status (`order_not_invoiceable` for a draft or cancelled order), customer, currency and number, and its lines' item, description, unit price and account, copied to the invoice. The contract has no tax rate, so the lines carry no tax | Wired; order serves it |
| `POST /v1/sales/orders/{id}/invoice` | Fulfillment | gRPC `zerpto.fulfillment.v1` `Deliveries/ListPostedDeliveryLines` (contract.proto, untagged after v0.1.3) | The order's posted delivery lines, or those of the `delivery_ids` asked for (`unknown_delivery`, `delivery_not_posted`); `nothing_to_invoice` and `delivery_already_invoiced` are checked against this service's own invoices | Wired; fulfillment serves it |
| `POST /v1/sales/orders/{id}/invoice` | Partner | gRPC `zerpto.partner.v1` `Customers/GetCustomer` | The order's customer (`unknown_customer`, `customer_archived`); the default `due_date` | Wired; partner serves it |
| `POST /v1/sales/orders/{id}/invoice` | IAM | gRPC `zerpto.iam.v1` `Tenants/GetTenant` | The base currency (`currency_mismatch` for the order's currency) and the tenant's today, the default `invoice_date` | Wired; IAM serves it (no `timezone` yet, so `Asia/Jakarta`) |
| `POST /v1/ar/invoices/{id}/confirm`; `POST /v1/ar/invoices/{id}/void` | NATS JetStream (consumers: order and fulfillment, planned) | Event `zerpto.invoicing.ar_invoice.posted` / `.voided` through the zerpto-core outbox and relay, stream `INVOICING` | Tell readers what each posted or voided invoice line bills | Wired; the relay publishes when `EVENTS_ENABLED` (off in development, on in production) |
| Invoice and bill screens (`../federation`) | Partner | REST from the browser: `GET /v1/partner/customers`, `GET /v1/partner/vendors`, `GET /v1/partner/vendors/{id}` and `/customers/{id}` | Customer and vendor pickers and names | Wired in the frontend; served by partner |
| Invoice and bill screens (`../federation`) | Inventory | REST from the browser: `GET /v1/catalog/items`, `GET /v1/catalog/items/{id}` | Item pickers and names; item codes and units on the document pages and forms | Wired in the frontend; served by inventory |
| Invoice and bill screens (`../federation`) | Accounting | REST from the browser: `GET /v1/accounting/accounts` | Account pickers and names | Wired in the frontend; served by accounting |
| Invoice and bill screens (`../federation`) | Tax (no service project yet) | REST from the browser: `GET /v1/tax-rates` | Tax rate pickers | Wired in the frontend; not served (no tax service yet) |
| Invoice and bill screens (`../federation`) | Reference data | REST from the browser: `GET /v1/ref/currencies` | Currency picker | Wired in the frontend; served by reference-data |
| Invoice and bill screens (`../federation`) | IAM | REST from the browser: `GET /v1/iam/tenant` | The tenant's base currency as the default | Wired in the frontend; served by IAM |
| Vendor bill screens (`../federation`) | Fulfillment | REST from the browser: `GET /v1/purchasing/receipts/{id}` and `GET /v1/purchasing/receipts?vendor_id=&status=posted`, with `zerpto.fulfillment.purchasing.read` or `.manage` | Numbers and dates of the receipts a bill covers; the receipt lines a new or draft bill can be made from (what is already billed is worked out from this service's own bills). Left out when refused or failing | Wired in the frontend; served by fulfillment |
| Vendor bill screens (`../federation`) | Order | REST from the browser: `GET /v1/purchasing/orders/{id}`, with `zerpto.order.purchasing.read` or `.manage` | Numbers, dates and statuses of the purchase orders behind those receipts, and of an order a list or new bill is linked to (`?order=po-`: its vendor and lines); the description, price and tax rate a line made from a receipt starts with. Left out when refused or failing | Wired in the frontend; served by order |
| Vendor bill page (`../federation`) | Payment | REST from the browser: `GET /v1/ap/payments?vendor_id=&status=posted` (every page: there is no filter by bill), with `zerpto.payment.ap.read` or `.manage` | The payments allocated to the bill. Left out when refused or failing; `amount_due` stays this service's own figure | Wired in the frontend; served by payment |
| Customer invoice screens (`../federation`) | Order | REST from the browser: `GET /v1/sales/orders?customer_id=`, `GET /v1/sales/orders/{id}`, with `zerpto.order.sales.read` or `.manage` | The orders behind an invoice, and the order to invoice from. Left out when refused or failing | Wired in the frontend; served by order |
| Customer invoice screens (`../federation`) | Fulfillment | REST from the browser: `GET /v1/sales/deliveries?sales_order_id=`, with `zerpto.fulfillment.sales.read` or `.manage` | Numbers, dates and delivered quantities of the deliveries behind an invoice, and those to invoice from. Left out when refused or failing | Wired in the frontend; served by fulfillment |
| Customer invoice page (`../federation`) | Payment | REST from the browser: `GET /v1/ar/payments?customer_id=` (every page: there is no filter by invoice), with `zerpto.payment.ar.read` or `.manage` | The payments allocated to the invoice. Left out when refused or failing | Wired in the frontend; served by payment |
| Vendor bill form (`../federation`) | Order | REST from the browser: `GET /v1/purchasing/settings`, with `zerpto.order.purchasing.read` or `.manage` | The price tolerance (default 2% when unreadable) for the live price-match chip on a bill line | Wired in the frontend; served by order |
| Customer invoice form (`../federation`) | Fulfillment | REST from the browser: `GET /v1/sales/deliveries?status=posted` (every page: there is no read by id), for a `?delivery=dn-…` link without `?order=` on a new invoice | Which order a linked delivery belongs to | Wired in the frontend; served by fulfillment |
| Customer invoice pages (`../federation`): flow bar steps and "Record payment" | Order, Fulfillment, Payment | Links from the browser: `/order/sales/{id}`, `/fulfillment/deliveries/{id}`, `/payment/ar/{id}`, `/payment/ar/new?invoice=` | Navigation along the document chain; each needs that extension's read permission, "Record payment" `zerpto.payment.ar.manage` | Wired in the frontend |
| Vendor bill pages (`../federation`): flow bar steps and "Record payment" | Order, Fulfillment, Payment | Links from the browser: `/order/purchasing/{id}`, `/fulfillment/receipts/{id}`, `/payment/ap/{id}`, `/payment/ap/new?bill=` | Navigation along the document chain; each needs that extension's read permission, "Record payment" `zerpto.payment.ap.manage` | Wired in the frontend |
| Invoice and bill pages (`../federation`): quotation steps, the customer and vendor page link | Quotation, Partner | Links to those services' pages | Navigation along the document chain | Not built: shown disabled with a "Soon" badge; see `../todo.md` |
| _TBD_ | _TBD_ | _gRPC / event / queue job_ | _TBD_ | _Not decided yet_ |

## The HTTP layer

Every endpoint lives under `src/http/<version>/` in three folders, and the
pieces they use come from `zerpto_core::http`:

```
src/http/v1/
  requests/     what the client sends, with validate()
  response/     what the service returns (DTOs)
  controllers/  handlers: parse, call a model method, render
  routing.rs    which handler answers which path
```

Adding an endpoint, for example `POST /v1/ar/invoices`. The sketch is shortened
and simpler than the real code in `src/http/v1/` and `src/models/ar_invoices/`; the REST spec is authoritative for fields, errors and
the `Idempotency-Key` header.

**1. Response** (`response/ar_invoices.rs`). DTOs derive `TS` for TypeScript
bindings, and ids leave the service in their prefixed form.

```rust
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::ids::ApiIds;

use crate::models::ar_invoices;

#[derive(Debug, Serialize, Deserialize, TS)]
pub struct ArInvoice {
    pub id: String,
    pub number: String,
    // the other fields of the `ArInvoice` schema
}

impl From<&ar_invoices::Model> for ArInvoice {
    fn from(invoice: &ar_invoices::Model) -> Self {
        Self {
            id: ApiIds::new(ar_invoices::PREFIX).encode(&invoice.id), // "inv"
            number: invoice.number.clone(),
        }
    }
}
```

**2. Request** (`requests/ar_invoices.rs`). Rules go on the fields with the
`validator` crate, and `ValidatedJson` checks them before the handler runs.
Shared rules (`name`, `code`, `amount`, `tax_id`, `date`) are in
`zerpto_core::validation::rules`; a rule that spans fields is one struct-level
`schema` rule (for example `rules::date_range`). `into_domain()` then trims and
parses the checked body into the value the model takes.

```rust
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::http::{ids::ApiIds, problem::Problem};

use crate::models::ar_invoices::NewArInvoice;

#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateArInvoiceRequest {
    pub customer_id: String,
    #[validate(custom(function = "zerpto_core::validation::rules::date"))]
    pub invoice_date: String,
    // currency, lines, due_date, notes: see `ArInvoiceInput`
}

impl CreateArInvoiceRequest {
    pub fn into_domain(self) -> Result<NewArInvoice, Problem> {
        // `cus` is partner's prefix; partner says whether the customer exists.
        let customer_id = ApiIds::new("cus")
            .parse(self.customer_id.trim())
            .ok_or_else(|| Problem::unprocessable("unknown_customer", "Unknown customer."))?;
        Ok(NewArInvoice { customer_id, invoice_date: self.invoice_date.trim().to_string() })
    }
}
```

A failed rule never reaches the handler. The client gets a `422` with every
problem listed (see "What the client sees"). Rules that need the database, such
as uniqueness, belong on the model and return a `409`.

**3. Controller** (`controllers/ar_invoices.rs`). Keep it thin: check who is
calling, take the checked body, call the model, render with
`json(status, data, meta)`.

```rust
use axum::{extract::State, http::StatusCode};
use loco_rs::prelude::*;
use zerpto_core::{
    helpers::json,
    http::{envelope::EmptyMeta, ids::ApiIds, problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use crate::{
    http::v1::{requests::ar_invoices::CreateArInvoiceRequest, response::ar_invoices::ArInvoice},
    models::ar_invoices,
};

#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    ValidatedJson(body): ValidatedJson<CreateArInvoiceRequest>,
) -> ApiResult {
    // Asks the IAM service, every time; 403 if not allowed.
    session.require_any(&ctx, &["ar.manage"]).await?;
    let tenant_id = ApiIds::new("ten").require(session.require_tenant()?)?;

    let invoice = ar_invoices::Model::create(&ctx.db, tenant_id, body.into_domain()?).await?;
    Ok(json(StatusCode::CREATED, ArInvoice::from(&invoice), EmptyMeta::default()))
}
```

**4. Route** (`routing.rs`). A route group has one prefix, so add one `Routes`
per controller to the returned list. Keep the `with_request_id` layer so errors
quote the request id.

```rust
Routes::new()
    .prefix("/v1/ar/invoices")
    .add("/", post(ar_invoices::create))
    .layer(from_fn(with_request_id)),
```

Declare each new file in its folder's `mod.rs`; a handler that is not routed
returns 404.

### What the client sees

Success is always `{ "data": ..., "meta": {...} }`. Errors are always
`{ "error": { "message", "request_id" } }`, plus `details` (a list of
`{field, message}`) on a failed validation (`422`); there is no `code` or
`field`, so clients go by the HTTP status. Build errors with `Problem::bad_request`, `unauthorized`, `forbidden`,
`not_found`, `conflict` or `unprocessable`. Any other error (a database failure,
for instance) becomes a generic `500 internal_error`, is logged and goes to
Sentry with the request id.

### Lists and paging

```rust
Query(paging): Query<Paging>,     // ?page=2&per_page=25 (default 25, max 100)
uri: Uri,
// ...
let page = ar_invoices::Model::list(&ctx.db, tenant_id, &paging.resolve()?).await?;
Ok(json(
    StatusCode::OK,
    page.page.iter().map(ArInvoice::from).collect::<Vec<_>>(),
    PageListMeta { pagination: PagePagination::new(&page.meta, &uri) },
))
```

For long or fast-changing lists use `CursorPaging` (`?limit=&cursor=`) and
`CursorListMeta` instead. `meta.pagination` carries `self`, `first`, `prev`,
`next` and `last` links.

### Ids

Inside the service, an id is a plain UUIDv7. Over HTTP it is prefixed:
`inv-0191a3c2-...`. Encode with `ApiIds::new(PREFIX).encode(&id)`, decode with
`ApiIds::new(PREFIX).require(text)?` (a wrong prefix or a malformed id is a `404`).
This service defines its own prefixes (the list is in [AGENTS.md](AGENTS.md));
`zerpto-core` registers none. A prefix is unique across all services.

### Other helpers

- **Create endpoints that must not run twice:** `idempotency::IdempotencyKey`
  (`from_headers`, `recall`, `remember`) (the `Idempotency-Key` header, kept 24 hours).
- **PATCH bodies:** `Nullable<T>` tells a missing field from `null` from a value.
- **Query-string dates and timestamps:** `filters::QueryParam::new(value, name, code).timestamp()` / `.date()`.
- **Money and quantity:** strings, never floats; see `helpers::{format_amount,
  format_price, format_quantity, parse_amount}`.

### Testing an endpoint

Request tests boot the app against the test Postgres (`config/test.yaml`, which
recreates the schema on each run). `docker-compose.yml` creates only the
development database, so create the test one once:

```sh
docker compose exec postgres createdb -U loco zerpto_invoicing_test
```

See `tests/requests/health.rs`, which checks the built-in probes:

```rust
request::<App, _, _>(|request, _ctx| async move {
    let response = request.get("/_health").await;
    assert_eq!(response.status_code(), 200);
}).await;
```

Endpoints that need a signed-in caller need a token signed with the test
`JWT_SECRET`, and a stand-in for the IAM service, since permission checks
call it over gRPC.

## More

- [AGENTS.md](AGENTS.md): architecture, rules and every building block (events,
  queue jobs, scheduler, relay, Sentry).
- [Loco documentation](https://loco.rs/docs/)
