# Invoicing: what the design wants that the contracts don't give yet

The new screens in `federation/` follow the dummy design (`web.app/src/components/dummy/`):

- `/dummy/invoicing/`
- `/dummy/fulfillment/receipts/[id]/bills/new`
- `/dummy/fulfillment/deliveries/[id]/invoices/new`

This file lists where the design needs more than `contract.openapi` (`specs/services/invoicing.yaml`), `contract.proto`
and `contract.event` offer today.

- **Nothing here is built or faked.** An item is either left out, or shown disabled with a "Soon" badge.
- **This file only describes changes.** It does not change any contract.

## How to read this file

1. [Summary](#summary): the whole gap on one page.
2. [Missing REST API](#missing-rest-api), then [gRPC](#grpc) and [events](#events): what to build, and why.
3. [What the UI does meanwhile](#what-the-ui-does-meanwhile): what users see today.
4. [Needs from other services](#needs-from-other-services): work that is not ours.
5. [Open questions](#open-questions): decisions to confirm.

## Summary

| Area | What is missing | Who acts |
| --- | --- | --- |
| Bills | Approval flow when a price is over the tolerance | invoicing + contract.openapi |
| Bills and invoices | Tax invoice number, several files per bill | invoicing + contract.openapi |
| Lists | Search, status counts, "open" and "overdue" filters, sorting by money columns | invoicing + contract.openapi |
| Documents | Paid amount, payment terms, who entered it | invoicing |
| Links between services | A route agreement for jumping to orders, receipts, deliveries, payments, customers, vendors. The sales order, purchase order, delivery, receipt and payment links use the other extensions' paths as they are today | host + order, fulfillment, payment, partner |
| Fulfillment | Read one delivery, unbilled quantity per receipt line | fulfillment |
| Activity card | An audit service | audit |
| SDK | Pinned SDK is older than the contract | web.sdk (regenerate) |

## Missing REST API

Each item says what is missing, why the screen needs it, and who acts.

### Bills: approval

**1. Approval of a bill.** Needs a `pending_approval` status, `POST /v1/ap/invoices/{id}/submit`, and approve and reject
calls.
- Why: when a price is over the tolerance, the dummy's main button becomes "Submit for approval", and the list has a
  "Pending approval" tab. Today, posting such a bill is refused with `three_way_mismatch`.
- Who: invoicing service and `contract.openapi`. Approvals may belong to a separate workflow service.

### Fields missing on documents

**2. Tax invoice number.** Add `tax_invoice_number` to `ArInvoice` and `ApInvoice`, and to their inputs.
- Why: both forms and the bill "About" panel show it.
- Who: invoicing service and `contract.openapi`.

**6. Paid amount and payment terms.** Add `paid_amount` and `payment_terms_days` to a document.
- Why: the dummy shows "Paid" and the terms. Today the screen works "paid" out as `total` minus `amount_due`, and reads the
  terms from the partner.
- Who: invoicing service.

**7. Several files per bill, with a kind.** Add `documents[]` with `kind` (vendor invoice, tax invoice, other). Also allow
files on an AR invoice, which the contract has none for.
- Why: the dummy shelf wants the tax invoice file beside the vendor invoice. A bill keeps one `document_id` today.
- Who: invoicing service and `contract.openapi`.

**9. Entered by, and activity.** Add `created_by` and `updated_by`, plus a read of the audit trail.
- Why: the "About" panel and the activity card name a person.
- Who: invoicing service and the audit service.

**10. Notes when creating from a delivery.** Add `notes` to `InvoiceFromSalesOrderInput`.
- Why: the form creates the draft, then sends a second call to PATCH the notes.
- Who: invoicing service and `contract.openapi`.

### Lists

**3. Search and counts.** Add `q` to both lists, and `meta.counts` per status.
- Why: the search box only searches the rows already loaded. The tab counts take four to seven `per_page=1` calls per list.
- Who: invoicing service and `contract.openapi`.

**4. "Open" and "overdue" filters.** Add `status=open` (posted or partly paid) and `overdue=true`.
- Why: the "Open" and "Overdue" tabs read two statuses and merge them in the browser, across every page.
- Who: invoicing service and `contract.openapi`.

**5. Sort by total, paid and amount due.** Add `sort=total` and `sort=amount_due`.
- Why: the dummy sorts those columns. The API sorts by number and dates only.
- Who: invoicing service and `contract.openapi`.

### Other fixes

**8. Read one delivery, and a customer filter in the SDK.** Add `GET /v1/sales/deliveries/{id}`. Make `customer_id` on the
delivery list reach the SDK.
- Why: opening `?delivery=dn-…` has to list every posted delivery to find one. The contract has `customer_id` on the
  list, but the pinned SDK does not.
- Who: fulfillment and `contract.openapi`. `web.sdk` must be regenerated.

**11. Permission of the summaries.** `customer-summaries` and `vendor-summaries` name `zerpto.invoicing.invoices.read`.
The manifest does not declare that permission. It declares `ar.read` and `ap.read`.
- Why: the pickers' "outstanding" and "overdue" figures are hidden whenever the call is refused.
- Who: invoicing service. Fix the description or the permission.

**12. Pinned SDK is out of date.** It lacks the summaries, the `ArInvoiceLine` source fields and `id` on line input. The
screens read the raw body or call `apiFetch` directly instead. It also lacks the lists' `sales_order_id`, `delivery_id`,
`purchase_order_id` and `goods_receipt_id`, which the screens put on the URL with a request middleware
(`api/invoices.ts`).
- Who: `web.sdk`, regenerated.

**13. Where a bill line comes from.** Add read-only `purchase_order_id`, `purchase_order_line_id` and `goods_receipt_id`
to `ApInvoiceLine` (bill lines are `InvoiceLine` today, with `receipt_line_id` only), as `ArInvoiceLine` has its source.
- Why: a reader of bills has to read the order's receipts to tell which lines are its own. The service stores all
  three already.
- Who: `contract.openapi` and invoicing service.

**14. Documented but not built.** On the lists: `q`, `overdue`, `status=open` and `pending_approval`, sorting by `total`,
`amount_due`, `paid_amount`, the party name and `vendor_invoice_number`, `meta.counts`. `POST /v1/purchasing/bills` and
`POST /v1/purchasing/orders/{id}/bill` are not built either: the screens make a bill from receipts or an order with
`POST /v1/ap/invoices`.
- Who: invoicing service.

## gRPC

Nothing is needed for the screens, because they use REST.

One optional improvement: a single read that returns a vendor's unbilled receipts, with their order prices and the
tolerance. It would replace four REST reads in the bill form (`receipts`, `orders`, `settings`, and this service's own
bills). Fulfillment and order already serve the parts.
- Who: invoicing service and `contract.proto`.

## Events

1. **Bill approval events:** `zerpto.invoicing.ap_invoice.approval_requested` and `.approved`. They only make sense once
   the approval flow (API item 1) exists.
   - Today only `ar_invoice.posted` and `ar_invoice.voided` are published. There is no `ap_invoice.*` event.
   - Who: invoicing service and `contract.event`.
2. **The audit service** is only planned. It has no consumer yet (see `contract.event/README.md`). The activity card needs
   it.

## What the UI does meanwhile

A disabled item shows a small "Soon" badge (`Segera`). The badge components are in
`federation/remote/components/soon.tsx`: `SoonButton`, `SoonLink`, `SoonCard`, `SoonField`, and `SoonFigure`, which is not
used yet. The texts are in `messages.ts`, under `soon`.

### Shown, with a "Soon" badge

| Item | Where | Why it isn't live | What unblocks it |
| --- | --- | --- | --- |
| Flow bar step: Quotation (bill) | detail, new (from a receipt) and edit pages | No record links a bill or its purchase order to a vendor quotation, and there is no quotation page | Quotations in the order service, and a quotation page |
| Flow bar step: Quotation (invoice) | detail, new (from a delivery) and edit pages | The order service returns `quotation_id` as null and quotation has no view page | Quotations in the order service, and a quotation page |
| "Open customer" / "Open vendor" link | detail, new, edit | Leads into the partner extension | The same route agreement |
| "Submit for approval" button (replaces "Post" when a price is over the tolerance) | new bill | No approval in the contract | API item 1 |
| Tax invoice number field | new and edit, bill and invoice | No field in the contract | API item 2 |
| Tax invoice file note on the shelf | new and edit bill | A bill holds one file | API item 7 |
| Activity card | detail | No audit service | Audit service (see [Needs from other services](#needs-from-other-services), item 4) |

The flow bars link the documents a document comes from, each only with that extension's read permission: an
invoice's sales orders (`/order/sales/{id}`) and deliveries (`/fulfillment/deliveries/{id}`), from the lines' source,
and its payments (`/payment/ar/{id}`), from the customer's payments allocated to it;
a bill's purchase orders (`/order/purchasing/{id}`) and goods receipts (`/fulfillment/receipts/{id}`), from its
receipts, and its payments (`/payment/ap/{id}`), from the vendor's payments allocated to it. These paths are written in `federation/remote/router.ts` (`salesChainPaths`, `billChainPaths`), copied from
those extensions' routers: a change there breaks the link until a route agreement exists.

"Record payment" on a posted or partly paid invoice or bill with an amount due opens `/payment/ar/new?invoice={id}` or
`/payment/ap/new?bill={id}` in the payment extension, for a user with `zerpto.payment.ar.manage` or
`zerpto.payment.ap.manage`.

Numbers of other services' documents (receipts, orders, deliveries, payments) in lists, tables and the "About" panel are
plain text, not links.

### Left out (not shown at all)

Leaving these out doesn't confuse anyone:

- The **"Pending approval" list tab** (API item 1). `SegmentedControl` can't disable an option, so a "Soon" tab can't be drawn.
- **List sorting on Total, Paid, Amount due** (API item 5), and the **Tax invoice** list column (API item 2).
- **Print, duplicate, the "entered by" block**, and the vendor's invoice date as a separate field (the bill date is used).
- **AP credit notes and the AR/AP aging reports.** The contract has them, but the design has no screen for them (the dummy
  `/dummy/invoicing/` has bills and invoices only). Nobody asked for them here.
- The dummy's separate **"bill without receipt" account select.** The line's account combobox does that job. A line
  without a receipt needs an account or an item.

### Ideas for `@zerpto/ui`

Not edited. Report these to the web.ui owner:

1. `FlowStage.soon`: a badge on the stage and a `title`, so a disabled step reads "Soon" without changing its label.
2. A shared `SoonBadge`, and a disabled-with-badge button and link. The pilot has a copy, and so does this service.
3. A `disabled` option on `SegmentedControl`, so a "Pending approval" tab can be shown but not selected.
4. A sticky Save/Cancel bar, and a `MatchChip` (the price-match chip on a document line) for line tables.
5. `useEditableAttachments`: an option for a single file (adding replaces), and a `kind` select that can be hidden when
   only one kind is on offer.
6. `RichPicker`: a `size="md"` variant that also shows `stats`. The delivery picker uses it.

## Needs from other services

This describes work only. None of it is applied here.

1. **order, fulfillment, payment, partner: route agreement for links between extensions.** It could be a host route table
   or a manifest field. It must cover purchase order, goods receipt, delivery, sales order, payment and party pages. The
   links into this service are settled: IAM's menu entries plus the queries in
   [federation/README.md](federation/README.md#links-from-other-extensions).
2. **fulfillment:**
   - the unbilled quantity per line of a posted receipt (`billing_status` isn't kept yet);
   - a read of one delivery by id;
   - `customer_id` on the delivery list in the SDK.

   Meanwhile the form works out "billed" from this service's own documents.
3. **order:** a receipt line's order price in one read. Today it takes receipts, then each order. The same applies to sales
   order lines copied to an invoice.
4. **audit:** `GET /v1/audit/activities?subject_id=bil-…|inv-…`, for the activity card.
5. **payment:** a filter by bill and by invoice (`?invoice_id=`), so the payments card doesn't read every payment of the
   party.
6. **iam and host:** a decision on whether an extension's `apiFetch` may call another service's REST API. It does today,
   behind that service's permission. This service also reads other extensions' permission keys by name
   (`zerpto.fulfillment.purchasing.read` …), which the host rules discourage.
7. **partner:** the party's open balance in one call. Today this service's summaries serve the pickers.

## Open questions

Each one has the decision already taken, and a recommendation.

1. **Should a bill over the price tolerance be postable by someone with an override right, instead of waiting for approval?**
   - Taken: the main button is "Submit for approval", disabled with "Soon". The draft can still be saved.
   - Recommended: build approval (API item 1), and don't add an override.
2. **Is the vendor's invoice file required to post?** The design says yes. The contract leaves `document_id` optional.
   - Taken: required in the form, not in the API.
   - Recommended: keep the rule in the UI only.
3. **Should the invoice form offer "Without a delivery" (a typed invoice)?** The dummy leaves it out.
   - Taken: kept, because the contract supports it.
   - Recommended: confirm it, or drop it.
4. **Is the vendor invoice number required?** The form requires it on save and on post (the design). The API accepts it
   empty.
   - Recommended: keep.
5. **What is the default price tolerance when `GET /v1/purchasing/settings` can't be read** (no order permission)?
   - Taken: 2%.
   - Recommended: keep.
6. **What does "overdue" mean?** Posted or partly paid, with a due date before today and an amount due above zero. The
   browser works it out.
   - Recommended: the API returns it (API item 4).
7. **Can the user pick a currency?** No. It is read only (the tenant's base currency), and the API refuses any other. The
   old currency select is gone.
   - Recommended: keep.
8. **How many deliveries can one invoice cover?** The delivery picker offers one. The API can invoice several deliveries of
   an order in one call.
   - Recommended: keep one.
