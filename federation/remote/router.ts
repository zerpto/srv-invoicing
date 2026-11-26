import type { DocKind } from "./api/invoices";
import { BASE_ROUTE } from "./extension";

export type Route =
  | { page: "overview" }
  | { page: "list"; kind: DocKind }
  | { page: "new"; kind: DocKind }
  | { page: "detail"; kind: DocKind; id: string }
  | { page: "edit"; kind: DocKind; id: string }
  | { page: "not-found" };

/** Customer invoices (AR) and vendor bills (AP), each under its own list path. */
const LISTS: Record<DocKind, string> = {
  ar: `${BASE_ROUTE}/invoices`,
  ap: `${BASE_ROUTE}/bills`,
};

/**
 * What another page links in by, as a query of a list ("see all") or of the new page ("create"):
 * `?order=` (`so-` on invoices, `po-` on bills), `?delivery=dn-` (invoices) and `?receipt=gr-`
 * (bills).
 */
export type SourceLink = { order?: string; delivery?: string; receipt?: string };

const LINK_KEYS: Record<DocKind, (keyof SourceLink)[]> = {
  ar: ["order", "delivery"],
  ap: ["order", "receipt"],
};

/** The link in `search`. `?source=so-` or `gr-` (the older form) still works. */
export function sourceLink(kind: DocKind, search: string): SourceLink {
  const params = new URLSearchParams(search);
  const link: SourceLink = {};
  for (const key of LINK_KEYS[kind]) {
    const value = params.get(key);
    if (value) link[key] = value;
  }
  const source = params.get("source") ?? "";
  if (kind === "ar" && source.startsWith("so-")) link.order ??= source;
  if (kind === "ap" && source.startsWith("gr-")) link.receipt ??= source;
  return link;
}

/** `search` without the link, for "show all". */
export function withoutSourceLink(search: string) {
  const params = new URLSearchParams(search);
  for (const key of ["order", "delivery", "receipt", "source"]) params.delete(key);
  const query = params.toString();
  return query ? `?${query}` : "";
}

const linkQuery = (link: SourceLink) => {
  const query = new URLSearchParams(
    Object.entries(link).filter((entry): entry is [string, string] => Boolean(entry[1])),
  ).toString();
  return query ? `?${query}` : "";
};

/** App paths of the extension's pages. Build every link with these. */
export const paths = {
  overview: BASE_ROUTE,
  list: (kind: DocKind, link: SourceLink = {}) => `${LISTS[kind]}${linkQuery(link)}`,
  /** A new document made from what `link` names. */
  newFrom: (kind: DocKind, link: SourceLink) => `${LISTS[kind]}/new${linkQuery(link)}`,
  /** `party` presets the customer or vendor of the new document. */
  new: (kind: DocKind, party?: string) =>
    `${LISTS[kind]}/new${party ? `?party=${encodeURIComponent(party)}` : ""}`,
  detail: (kind: DocKind, id: string) => `${LISTS[kind]}/${encodeURIComponent(id)}`,
  edit: (kind: DocKind, id: string) => `${LISTS[kind]}/${encodeURIComponent(id)}/edit`,
};

/**
 * Pages of other extensions that the sales flow bar links to (their `federation/remote/router.ts`),
 * by the ids their APIs give (`so-`, `dn-`). Link them only for a user who may read the document.
 */
export const salesChainPaths = {
  order: (orderId: string) => `/order/sales/${encodeURIComponent(orderId)}`,
  delivery: (deliveryId: string) => `/fulfillment/deliveries/${encodeURIComponent(deliveryId)}`,
  /** A customer payment (`pay-`) in the payment extension; needs its `ar.read`. */
  payment: (paymentId: string) => `/payment/ar/${encodeURIComponent(paymentId)}`,
  /**
   * The payment extension's new customer payment, started from a posted invoice (`inv-`); needs its
   * `ar.manage`.
   */
  recordPayment: (invoiceId: string) => `/payment/ar/new?invoice=${encodeURIComponent(invoiceId)}`,
};

/**
 * The same for the bill flow bar: purchase orders (`po-`) in the order extension, goods receipts
 * (`gr-`) in fulfillment and vendor payments in payment.
 */
export const billChainPaths = {
  order: (orderId: string) => `/order/purchasing/${encodeURIComponent(orderId)}`,
  receipt: (receiptId: string) => `/fulfillment/receipts/${encodeURIComponent(receiptId)}`,
  /** A vendor payment (`apy-`) in the payment extension; needs its `ap.read`. */
  payment: (paymentId: string) => `/payment/ap/${encodeURIComponent(paymentId)}`,
  /**
   * The payment extension's new vendor payment, started from a posted bill (`bil-`); needs its
   * `ap.manage`.
   */
  recordPayment: (billId: string) => `/payment/ap/new?bill=${encodeURIComponent(billId)}`,
};

/** Which page the host's current pathname asks for. */
export function matchRoute(path: string): Route {
  const clean = path.replace(/\/+$/, "") || "/";
  if (clean === BASE_ROUTE) return { page: "overview" };
  for (const kind of ["ar", "ap"] as const) {
    const list = LISTS[kind];
    if (clean === list) return { page: "list", kind };
    if (!clean.startsWith(`${list}/`)) continue;
    const [segment, action, ...rest] = clean.slice(list.length + 1).split("/");
    if (segment === "new" && !action) return { page: "new", kind };
    const id = decodeURIComponent(segment);
    if (id && !action) return { page: "detail", kind, id };
    if (id && action === "edit" && rest.length === 0) return { page: "edit", kind, id };
  }
  return { page: "not-found" };
}
