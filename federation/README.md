# Invoicing frontend

The pluggable frontend of the invoicing service: a first-party extension for the web app
(`web.app`) to load at run time. The theme and components come from [`@zerpto/ui`](../../web.ui).
The backend is in [`../service`](../service).

It has the customer invoice (AR) and vendor bill (AP) screens, in English and Bahasa Indonesia:

| Path                                      | Screen                                                                                                                                                                                                                                                                                                        | API                                                                               |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `/invoicing`                              | Links to the lists the user may see                                                                                                                                                                                                                                                                           |                                                                                   |
| `/invoicing/invoices`, `/invoicing/bills` | List with paging ("load more"), filter tabs with counts (All, Draft, Open, Overdue, Paid), a search over the loaded rows, a customer or vendor filter, sorting by number, date or due date, a row menu (`?status=`, `?party=`, `?sort=`), and the source filters below (`?order=`, `?delivery=`, `?receipt=`) | `GET /v1/ar/invoices`, `GET /v1/ap/invoices`                                      |
| `/invoicing/invoices/new`                 | A large customer picker first, then a delivery of that customer still to invoice, or a draft typed in; `?party=`. Or, from `?order=so-…` / `?delivery=dn-…`, everything left to invoice of it (see below)                                                                                                     | `POST /v1/ar/invoices`, `POST /v1/sales/orders/{id}/invoice`                      |
| `/invoicing/bills/new`                    | A large vendor picker first, then "from receipts" (several) or "without a receipt", live price match, the vendor's invoice file; "Post" saves and confirms it. `?party=`, `?receipt=gr-…`, `?order=po-…` (see below)                                                                                          | `POST /v1/ap/invoices`, `…/{id}/confirm`, `POST /v1/purchasing/invoice-documents` |
| `…/{id}`                                  | A read-only document page. Edit and Post on a draft, Void in the "…" menu on a posted one                                                                                                                                                                                                                     | `GET …/{id}`, `POST …/{id}/confirm`, `POST …/{id}/void`                           |
| `…/{id}/edit`                             | Edit a draft (sends only the changed fields); a bill can be posted from here                                                                                                                                                                                                                                  | `PATCH …/{id}`                                                                    |

Pickers and names come from other services over REST, through the host's `apiFetch`: customers and
vendors (`/v1/partner/customers`, `/v1/partner/vendors`), items (`/v1/catalog/items`), accounts
(`/v1/accounting/accounts`), tax rates (`/v1/tax-rates`), currencies (`/v1/ref/currencies`) and the
base currency (`/v1/iam/tenant`). A lookup that fails only degrades its field: the party and item
pickers become plain id inputs, and names show as the id or "Unknown".

### Document pages and forms

View, create and edit pages are built from the document kit in `@zerpto/ui` (`DocumentPage`,
`DocCard`, `FlowBar`, `EditableTable`). The customer or vendor line shows what is outstanding and
overdue between you, added up from this service's own list for that party. The rest of each chain is
read from the services that own it, each only with that extension's permission:

| Part                                            | API                                                      | Permission                                     |
| ----------------------------------------------- | -------------------------------------------------------- | ---------------------------------------------- |
| Invoice: orders (view, edit, list, new)         | `GET /v1/sales/orders`, `/{id}` (order)                  | `zerpto.order.sales.read`/`.manage`            |
| Invoice: deliveries (view, list, forms)         | `GET /v1/sales/deliveries?sales_order_id=` (fulfillment) | `zerpto.fulfillment.sales.read`/`.manage`      |
| Invoice: payments (view, once posted)           | `GET /v1/ar/payments?customer_id=` (payment)             | `zerpto.payment.ar.read`/`.manage`             |
| Bill: receipts (view, list, form from receipts) | `GET /v1/purchasing/receipts`, `/{id}` (fulfillment)     | `zerpto.fulfillment.purchasing.read`/`.manage` |
| Bill: purchase orders and ordered prices        | `GET /v1/purchasing/orders/{id}` (order)                 | `zerpto.order.purchasing.read`/`.manage`       |
| Bill: payments (view, once posted)              | `GET /v1/ap/payments?vendor_id=&status=posted` (payment) | `zerpto.payment.ap.read`/`.manage`             |
| Item codes and units                            | `GET /v1/catalog/items/{id}` (inventory)                 |                                                |

A part that is refused or fails is left out, never shown as zero. Neither payment list has a filter by
invoice, so all of the party's payments are read. A new invoice offers "From deliveries" only with
both sales permissions; a new bill offers "From receipts" only with the fulfillment one. Which
delivery and receipt lines are already billed is worked out from this service's own documents.

The customer invoice's flow bar (view, edit, new from a delivery) shows the sales orders and
deliveries named by the lines' source, or by the delivery chosen on the new page, and links them to
`/order/sales/{id}` and `/fulfillment/deliveries/{id}`. Its payment step lists the payments
allocated to a posted invoice and links them to `/payment/ar/{id}`. A posted or partly paid invoice
with an amount due also has "Record payment", which opens `/payment/ar/new?invoice={id}` in the
payment extension, for a user with `zerpto.payment.ar.manage`; see [`../todo.md`](../todo.md) for
what still keeps that form from saving. The vendor bill's flow bar (view, edit, new
from a receipt) does the same with the goods receipts the bill covers (on the new page, those on its
lines) and the purchase orders behind them, linked to `/fulfillment/receipts/{id}` and
`/order/purchasing/{id}`. Its payment step lists the vendor payments allocated to a posted bill and
links them to `/payment/ap/{id}`, and a posted or partly paid bill with an amount due has "Record
payment" (`/payment/ap/new?bill={id}`, for `zerpto.payment.ap.manage`). The paths are in
`remote/router.ts` (`salesChainPaths`, `billChainPaths`). A document typed by hand has its source
steps empty. Without the order, fulfillment or payment read permission the step is dimmed, with no link and no request; it is dimmed too while loading or
after a failed read. A bill's orders are known only from its receipts, so without the receipts the
purchase order step is dimmed as well.

Shown disabled with a "Soon" badge, for lack of an endpoint, data or a route agreement between
services: the flow bar's quotation step on an invoice and a bill, the link to the customer or vendor page, the activity log, the tax invoice number,
and "Submit for approval" (a bill priced more than the tolerance off its order cannot be posted).
Left out: printing, duplicating, a "Pending approval" tab. Every item, with what unblocks it, is in
[`../todo.md`](../todo.md). Numbers of other services' documents outside the flow bars are plain
text, not links.

The screens expect the permissions `ar.read`, `ar.manage`, `ap.read` and `ap.manage`
(`remote/permissions.ts`), which the manifest declares. The manifest has two menu entries: Sales
invoices (`/invoicing/invoices`, group `sales`, permission `ar.read`) and Purchase bills
(`/invoicing/bills`, group `purchases`, permission `ap.read`).

**`web.app` loads it once the extension is registered.** See [How the web app finds it](#how-the-web-app-finds-it).

One **Next.js 16** app serves everything on **one port, 3011**:

| URL                                         | What                                                |
| ------------------------------------------- | --------------------------------------------------- |
| <http://localhost:3011/>                    | Index page listing these URLs                       |
| <http://localhost:4011/manifest.yaml>       | The extension's manifest                            |
| <http://localhost:3011/mf/mf-manifest.json> | Module Federation manifest, the manifest's `remote` |
| `http://localhost:3011/mf/static/...`       | Remote entry, chunks and stylesheets                |

Next.js cannot expose Module Federation modules itself, so the federated UI in `remote/` is built
by **Rsbuild** (Module Federation 2.0) into `public/mf/`, which Next.js serves as static files. That
output is generated and gitignored.

The contract between host and extension (props, shared libraries, CSS scoping) is defined in
`web.ui`: read [its README](../../web.ui/README.md) and `src/extension.ts`. It is not repeated here.

## Set up and run

Needs Node 22.12 or later and pnpm. `@zerpto/ui` is linked from the local checkout
(`link:../../web.ui`, temporary while the document kit is not released), so `web.ui` must sit next to
this repository. `@zerpto/sdk` is downloaded from GitHub by `pnpm install`.

```bash
pnpm install
pnpm dev                      # for web.app, http://localhost:3011
pnpm dev:standalone           # alone, with a mock host, same address
pnpm build && pnpm start      # production
```

| Command                                       | What                                                               |
| --------------------------------------------- | ------------------------------------------------------------------ |
| `pnpm dev`                                    | Builds the remote, rebuilds it on change, and runs `next dev`      |
| `pnpm build`                                  | `public/mf/` (Rsbuild), then `next build`                          |
| `pnpm start`                                  | `next start` on what `pnpm build` made                             |
| `pnpm dev:standalone`                         | Rsbuild dev server with the mock host                              |
| `pnpm build:standalone`, `preview:standalone` | The mock host as a static site in `dist-standalone/`, and serve it |
| `pnpm typecheck`, `pnpm format:check`         | Checks                                                             |

- The remote is **always a production build**, so a `next dev` and a production web app can both
  load it. There is no hot reload inside the web app: after a change under `remote/`, reload the
  page. Use the standalone run for hot reload.
- The servers use the same port, so run one at a time. `pnpm dev` and `pnpm build` also write the
  same folders; run `pnpm build` again before `pnpm start`.
- Rsbuild prints a Module Federation warning that CORS options are not set. With `pnpm dev`, CORS
  is set in `proxy.ts`, not by an Rsbuild server.

### Standalone mock host

`remote/standalone/` stands in for the web app, with switches for language and dark mode. It passes
every permission of `remote/permissions.ts`, and its platform API (`mock-api.ts`) keeps invoices and
bills in memory and answers the lookups with canned data, plus a sales order with deliveries,
purchase orders with receipts and the payments behind both chains; anything else is `404`. It runs on
Rsbuild alone, without Next.js. It is never part of the build for the host, and `dist-standalone/`
must never be deployed for the web app.

## Settings

The port is `port` in [`extension.json`](extension.json). Override it with the `PORT` environment
variable (`PORT=3114 pnpm dev`), not in `.env`. The rest is in [`.env.example`](.env.example),
read when the server starts (no rebuild needed):

| Variable        | Default                   | What                                                                              |
| --------------- | ------------------------- | --------------------------------------------------------------------------------- |
| `EXTENSION_URL` | `http://localhost:<port>` | Public address of this app. The backend reads it too, for the manifest's `remote` |
| `WEB_APP_URL`   | `http://localhost:3000`   | The one origin allowed (CORS) to load the remote                                  |

## How the web app finds it

`invoicing` is a first-party extension, not a core one: it is registered in IAM with the address of its `manifest.yaml` (`POST /v1/iam/extensions`, then approved) and each company enables it. Nothing registers it yet. The backend serves the manifest at `/manifest.yaml`; the file is `../manifest.yaml`.

`web.app` loads an extension for a path only when a menu or settings menu entry of its manifest
owns that path (`web.app/src/lib/extension-routes.ts`). The two menu entries own
`/invoicing/invoices` and `/invoicing/bills` and every path below them (list, new, detail, edit).

### Links from other extensions

Other extensions reach these pages through IAM's menu (`GET /v1/iam/menu`), never a path of their
own: the entries are `zerpto.invoicing.invoices` and `zerpto.invoicing.bills`, each with a `route`
and a `create_route` (`../manifest.yaml`). The convention:

| Link                                                     | Opens                                                                   | Needs, besides this service's                        |
| -------------------------------------------------------- | ----------------------------------------------------------------------- | ---------------------------------------------------- |
| `<route>/<id>` (`inv-`, `bil-`)                          | The document                                                            | `ar.read` or `ap.read`                               |
| `<route>?order=<so-\|po-id>`                             | "See all": documents with a line from that order                        | read                                                 |
| `<route>?delivery=<dn-id>` (invoices)                    | Invoices with a line from that delivery                                 | read                                                 |
| `<route>?receipt=<gr-id>` (bills)                        | Bills with a line from that goods receipt                               | read                                                 |
| `<invoices create_route>?order=<so-id>`                  | A new invoice of everything delivered and not yet invoiced on the order | `ar.manage`, order and fulfillment `sales` read      |
| `<invoices create_route>?order=<so-id>&delivery=<dn-id>` | The same for that delivery only; `?delivery=` alone works too           | the same                                             |
| `<bills create_route>?receipt=<gr-id>`                   | A new bill with the receipt's lines still to bill                       | `ap.manage`, fulfillment `purchasing` read           |
| `<bills create_route>?order=<po-id>`                     | A new bill with the order's lines still to bill on any posted receipt   | `ap.manage`, order and fulfillment `purchasing` read |

A filtered list says so, with "Show all". A create link that can't be followed (no access, not
found, not posted, order draft or cancelled, nothing left) shows why, with links to the documents
it already has and to an empty form. The links work from a cold load and from in-app navigation
(the new page is keyed by the query).

The invoice is made by `POST /v1/sales/orders/{id}/invoice` with `delivery_ids` set to what the page
shows. A bill is made by `POST /v1/ap/invoices` with `receipt_line_id` lines:
`POST /v1/purchasing/bills` and `POST /v1/purchasing/orders/{id}/bill` are not built.

### Customer invoice lines from deliveries

A customer invoice made from a sales order's posted deliveries (`POST /v1/sales/orders/{id}/invoice`)
has lines that carry their source (`sales_order_id`, `sales_order_line_id`, `delivery_id`,
`delivery_line_id`). The detail page shows the sales order and delivery of such a line in their own
columns; the edit form keeps its item locked and sends every
kept line's `id` on `PATCH`, so the line keeps its source. The pinned `@zerpto/sdk` predates these
fields: `remote/api/line-sources.ts` reads them from the raw response and writes the ids into the
request body. Drop it once `web.sdk` is regenerated from the current spec and the pin is bumped.

### Follow-up (not built)

No entry owns the bare `/invoicing` (the overview page in `remote/router.ts`), so `web.app` shows
"not found" there. Reaching it would need another menu entry or a dedicated gate in `web.app`; not
decided.

## Layout

```
extension.json              key, route, port
app/page.tsx                index page
proxy.ts                    CORS for /mf/*
lib/config.ts               public URL and web app origin
rsbuild.config.ts           builds remote/ into public/mf/, or the standalone mock host
scripts/run.mjs             runs the processes of pnpm dev and pnpm start
remote/Routes.tsx           the exposed module: page switch
remote/router.ts            app paths and path matching
remote/messages.ts          every text, en and id
remote/permissions.ts       permission keys the screens expect, and access checks
remote/host.tsx             the host's props and the texts, as a React context
remote/api/                 SDK clients over apiFetch, queries, lookups, error handling
remote/lib/                 decimals (bigint, never floats), formatting, form values
remote/components/          document views and forms, pickers, line items editor, status badge
remote/pages/               one file per page
remote/hosted.ts            entry of the build for the host
remote/standalone/          mock host (never part of the hosted build)
```

## Writing pages

- `Routes` receives the whole pathname in `path`. Add a page in `router.ts` and `Routes.tsx`.
- Navigate with the `Link` and `navigate` props, never `window.location`.
- Do not add a `UiProvider` or `ExtensionScope` outside `remote/standalone/`: the host provides both.
- Call the platform API with the `apiFetch` prop only. Do not set `Authorization`. Show failures
  with `QueryError`. A new endpoint also needs a canned answer in `remote/standalone/mock-api.ts`.
- Permissions only hide controls; the service enforces access.
- Every text goes in `messages.ts` in both languages.
- The host's React and `@zerpto/ui` are used at run time, whatever versions are installed here.
- A portal you render yourself needs `useExtensionScope()`; see the `web.ui` README for this and the
  other CSS rules.

## Deploy

Run `pnpm build`, then `pnpm start` with `EXTENSION_URL=https://<public address>` and
`WEB_APP_URL=<web app origin>`. Don't let a proxy or CDN cache `mf-manifest.json` and
`manifest.yaml` for long; the files under `mf/static/` carry content hashes.
