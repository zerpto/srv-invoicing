/**
 * Customer invoices (AR, `/v1/ar/invoices`) and vendor bills (AP, `/v1/ap/invoices`). The two share
 * one shape apart from the party and a few AP-only fields, so the screens take a `kind`.
 */
import { useInfiniteQuery, useQueries, useQuery } from "@tanstack/react-query";
import {
  parseDate,
  type ApInvoice,
  type ApInvoiceInput,
  type ApInvoiceUpdate,
  type ArInvoice,
  type ArInvoiceInput,
  type InvoiceFromSalesOrderInput,
  type ArInvoiceUpdate,
  type InvoiceLineInput,
  type Middleware,
  type PagePagination,
} from "@zerpto/sdk";
import { useMemo } from "react";
import { type SourcedArInvoice, withLineIds, withLineSources } from "./line-sources";
import { useApiQuery } from "./query";
import { addDays, isOverdue, toDateInput, today } from "../lib/format";
import type { SourceLink } from "../router";
import { allRows } from "./lookups";
import { callApi, queryApi, type ActionError, type ActionResult } from "./result";
import { sdk } from "./sdk";

export type DocKind = "ar" | "ap";
/**
 * A customer invoice read on its own carries its lines' sources (`SourcedArInvoice`); one from the
 * list or an action's answer is a plain `ArInvoice`, whose lines have none.
 */
export type AnyInvoice = SourcedArInvoice | ArInvoice | ApInvoice;

/** `ArInvoiceUpdate` whose lines may name the stored line they keep (`ArInvoiceLineInput`). */
export type ArInvoiceChanges = Omit<ArInvoiceUpdate, "lines"> & {
  lines?: (InvoiceLineInput & { id?: string })[];
};
export type InvoiceStatus = ArInvoice["status"];

export const INVOICE_STATUSES: InvoiceStatus[] = [
  "draft",
  "posted",
  "partially_paid",
  "paid",
  "void",
];

export const AR_INVOICES = "/v1/ar/invoices";
export const AP_INVOICES = "/v1/ap/invoices";

/** The list path of a kind, which is also the cache key prefix of its queries. */
export const invoicesPath = (kind: DocKind) => (kind === "ar" ? AR_INVOICES : AP_INVOICES);

export function partyIdOf(invoice: AnyInvoice) {
  return "customerId" in invoice ? invoice.customerId : invoice.vendorId;
}

export function isBill(invoice: AnyInvoice): invoice is ApInvoice {
  return "vendorId" in invoice;
}

const PER_PAGE = 25;
/** The API's largest page. */
const ALL_PER_PAGE = 100;

/** The filters the spec offers on both lists (besides the creation dates, which no screen uses). */
export type InvoiceFilters = {
  status?: InvoiceStatus;
  /** `customer_id` on AR, `vendor_id` on AP. */
  partyId?: string;
  /** `YYYY-MM-DD`: due on or before. */
  dueBefore?: string;
  /** Only documents with a line from this order, delivery or goods receipt. */
  link?: SourceLink;
};

/** The query parameter of each link filter. */
const LINK_PARAMS: Record<DocKind, Partial<Record<keyof SourceLink, string>>> = {
  ar: { order: "sales_order_id", delivery: "delivery_id" },
  ap: { order: "purchase_order_id", receipt: "goods_receipt_id" },
};

/**
 * The pinned SDK predates the link filters: this puts them on the URL it builds. Drop it once
 * `web.sdk` is regenerated and the pin bumped.
 */
function linkMiddleware(kind: DocKind, link: SourceLink = {}): Middleware["pre"][] {
  const params = new URLSearchParams();
  for (const [key, name] of Object.entries(LINK_PARAMS[kind])) {
    const value = link[key as keyof SourceLink];
    if (value) params.set(name, value);
  }
  const query = params.toString();
  if (!query) return [];
  return [
    async ({ url, init }) => ({ url: `${url}${url.includes("?") ? "&" : "?"}${query}`, init }),
  ];
}

/** What the lists sort by, `-` for descending. */
export type InvoiceSort =
  "number" | "-number" | "invoice_date" | "-invoice_date" | "due_date" | "-due_date";

type InvoicePage = { data: AnyInvoice[]; pagination?: PagePagination };

/**
 * One page of GET /v1/ar/invoices or /v1/ap/invoices. Customer invoices come with their lines'
 * sources (sales order and delivery), read from the raw body.
 */
function fetchPage(
  kind: DocKind,
  filters: InvoiceFilters & { sort?: InvoiceSort },
  page: number,
  perPage: number,
  signal: AbortSignal,
): Promise<InvoicePage> {
  const common = {
    status: filters.status,
    dueBefore: filters.dueBefore ? parseDate(filters.dueBefore) : undefined,
    sort: filters.sort,
    perPage,
    page,
  };
  const link = linkMiddleware(kind, filters.link);
  if (kind === "ap") {
    return queryApi(() =>
      sdk.apInvoices
        .withPreMiddleware(...link)
        .listApInvoices({ ...common, vendorId: filters.partyId }, { signal }),
    );
  }
  return queryApi(async () => {
    const response = await sdk.arInvoices
      .withPreMiddleware(...link)
      .listArInvoicesRaw({ ...common, customerId: filters.partyId }, { signal });
    const raw = (await response.raw
      .clone()
      .json()
      .catch(() => undefined)) as { data?: unknown[] } | undefined;
    const parsed = await response.value();
    return {
      data: parsed.data.map((invoice, index) =>
        withLineSources(invoice, { data: raw?.data?.[index] }),
      ),
      meta: parsed.meta,
    };
  });
}

/** The list's filter tabs. "Pending approval" waits for an approval flow (see todo.md). */
export type ListTab = "all" | "draft" | "open" | "overdue" | "paid";
export const LIST_TABS: ListTab[] = ["all", "draft", "open", "overdue", "paid"];

/** Posted and not fully paid. */
const OPEN_STATUSES: InvoiceStatus[] = ["posted", "partially_paid"];

/** The day before today as `YYYY-MM-DD`: "due before" it is overdue. */
const yesterday = () => addDays(today(), -1);

/**
 * The matching invoices or bills, one page at a time ("load more"). `rows` is every loaded page.
 * `enabled: false` leaves it idle (another query serves the tab).
 */
export function useInvoiceList(
  kind: DocKind,
  filters: InvoiceFilters & { sort?: InvoiceSort },
  enabled = true,
) {
  const query = useInfiniteQuery({
    queryKey: ["get", invoicesPath(kind), { ...filters, perPage: PER_PAGE }, "infinite"],
    initialPageParam: 1,
    queryFn: ({ pageParam, signal }) => fetchPage(kind, filters, pageParam, PER_PAGE, signal),
    getNextPageParam: ({ pagination }) =>
      pagination && pagination.page < pagination.totalPages ? pagination.page + 1 : null,
    enabled,
  });
  const pages = query.data?.pages;
  const rows = useMemo<AnyInvoice[]>(() => pages?.flatMap((page) => page.data) ?? [], [pages]);
  return { ...query, rows };
}

/**
 * Every open (posted or partly paid) document, all pages, or only the overdue ones. The API filters
 * by one status, so the two are read and merged, then sorted here by `sort`.
 */
export function useOpenInvoices(
  kind: DocKind,
  filters: Omit<InvoiceFilters, "status"> & { sort?: InvoiceSort },
  overdue: boolean,
  enabled: boolean,
) {
  const query = useQuery<AnyInvoice[], ActionError>({
    queryKey: ["get", invoicesPath(kind), { ...filters, overdue }, "open"],
    queryFn: async ({ signal }) => {
      const dueBefore = overdue ? yesterday() : filters.dueBefore;
      const lists = await Promise.all(
        OPEN_STATUSES.map((status) =>
          allRows((page) =>
            fetchPage(kind, { ...filters, status, dueBefore }, page, ALL_PER_PAGE, signal),
          ),
        ),
      );
      const rows = lists.flat().filter((row) => !overdue || isOverdue(row));
      const sort = filters.sort ?? "-invoice_date";
      const field = sort.replace(/^-/, "");
      const key = (row: AnyInvoice) =>
        field === "number"
          ? row.number
          : field === "due_date"
            ? toDateInput(row.dueDate)
            : toDateInput(row.invoiceDate);
      return rows.sort(
        (a, b) =>
          key(a).localeCompare(key(b), undefined, { numeric: true }) *
          (sort.startsWith("-") ? -1 : 1),
      );
    },
    enabled,
  });
  return query;
}

/**
 * How many documents each filter tab has under the other filters, from the lists' `total_items`:
 * a request of one row each (open and overdue add up their two statuses).
 */
export function useTabCounts(kind: DocKind, filters: Omit<InvoiceFilters, "status" | "dueBefore">) {
  const specs = [
    { key: "all" },
    { key: "draft", status: "draft" },
    { key: "paid", status: "paid" },
    { key: "posted", status: "posted" },
    { key: "partially_paid", status: "partially_paid" },
    { key: "posted_late", status: "posted", late: true },
    { key: "partially_paid_late", status: "partially_paid", late: true },
  ] as const;
  const results = useQueries({
    queries: specs.map((spec) => ({
      queryKey: ["get", invoicesPath(kind), { ...filters, ...spec, count: true }],
      queryFn: async ({ signal }: { signal: AbortSignal }) => {
        const page = await fetchPage(
          kind,
          {
            ...filters,
            status: "status" in spec ? (spec.status as InvoiceStatus) : undefined,
            dueBefore: "late" in spec ? yesterday() : undefined,
          },
          1,
          1,
          signal,
        );
        return page.pagination?.totalItems ?? null;
      },
    })),
  });
  const n = (key: string) => results[specs.findIndex((spec) => spec.key === key)].data ?? null;
  const sum = (a: number | null, b: number | null) => (a === null || b === null ? null : a + b);
  return {
    all: n("all"),
    draft: n("draft"),
    paid: n("paid"),
    open: sum(n("posted"), n("partially_paid")),
    overdue: sum(n("posted_late"), n("partially_paid_late")),
  } satisfies Record<ListTab, number | null>;
}

/**
 * Every invoice of a customer, or bill of a vendor (all pages): what they owe or are owed, and which
 * delivery or receipt lines are already on one. Idle without a party.
 */
export function usePartyDocuments(kind: DocKind, partyId: string | undefined) {
  return useQuery<AnyInvoice[], ActionError>({
    queryKey: ["get", invoicesPath(kind), { partyId }, "every"],
    queryFn: ({ signal }) =>
      allRows((page) => fetchPage(kind, { partyId }, page, ALL_PER_PAGE, signal)),
    enabled: Boolean(partyId),
  });
}

/**
 * GET /v1/ar/invoices/{id} or /v1/ap/invoices/{id}; idle without an id. A customer invoice comes
 * with its lines' sources (sales order and delivery), read from the raw body.
 */
export function useInvoice(kind: DocKind, id: string | undefined) {
  return useApiQuery(
    `${invoicesPath(kind)}/{id}`,
    { id: id ?? "" },
    async (request): Promise<{ data: AnyInvoice; meta: object }> => {
      if (kind === "ap") return await sdk.apInvoices.getApInvoice(request);
      const response = await sdk.arInvoices.getArInvoiceRaw(request);
      const raw: unknown = await response.raw
        .clone()
        .json()
        .catch(() => undefined);
      const parsed = await response.value();
      return { data: withLineSources(parsed.data, raw), meta: parsed.meta };
    },
    { enabled: Boolean(id) },
  );
}

/** POST /v1/ar/invoices */
export function createArInvoice(body: ArInvoiceInput, key: string) {
  return callApi(() =>
    sdk.arInvoices.createArInvoice({ idempotencyKey: key, arInvoiceInput: body }),
  );
}

/** POST /v1/ap/invoices */
export function createApInvoice(body: ApInvoiceInput, key: string) {
  return callApi(() =>
    sdk.apInvoices.createApInvoice({ idempotencyKey: key, apInvoiceInput: body }),
  );
}

/**
 * PATCH /v1/ar/invoices/{id}. Only the fields passed are changed; `lines` replaces the list, so
 * each stored line to keep is sent with its `id` (a line from a delivery keeps its source only so).
 */
export function updateArInvoice(id: string, body: ArInvoiceChanges) {
  const ids = body.lines?.map((line) => line.id);
  const arInvoiceUpdate: ArInvoiceUpdate = {
    ...body,
    lines: body.lines?.map(({ id: _id, ...line }) => line),
  };
  return callApi(() =>
    sdk.arInvoices.updateArInvoice({ id, arInvoiceUpdate }, async ({ init }) => ({
      // The SDK's serializer leaves `id` out; put it back before the body is sent.
      body: ids ? (withLineIds(init.body, ids) as typeof init.body) : init.body,
    })),
  );
}

/** PATCH /v1/ap/invoices/{id}. Only the fields passed are changed; `lines` replaces the list. */
export function updateApInvoice(id: string, body: ApInvoiceUpdate) {
  return callApi(() => sdk.apInvoices.updateApInvoice({ id, apInvoiceUpdate: body }));
}

/** POST /v1/{ar|ap}/invoices/{id}/confirm: posts the draft to the ledger. */
export function confirmInvoice(
  kind: DocKind,
  id: string,
  key: string,
): Promise<ActionResult<AnyInvoice>> {
  return kind === "ar"
    ? callApi(() => sdk.arInvoices.postArInvoice({ id, idempotencyKey: key }))
    : callApi(() => sdk.apInvoices.postApInvoice({ id, idempotencyKey: key }));
}

/** POST /v1/{ar|ap}/invoices/{id}/void: reverses a posted document. */
export function voidInvoice(
  kind: DocKind,
  id: string,
  key: string,
): Promise<ActionResult<AnyInvoice>> {
  return kind === "ar"
    ? callApi(() => sdk.arInvoices.voidArInvoice({ id, idempotencyKey: key }))
    : callApi(() => sdk.apInvoices.voidApInvoice({ id, idempotencyKey: key }));
}

/**
 * POST /v1/sales/orders/{id}/invoice: a draft invoice for those posted deliveries' lines that no
 * invoice holds yet, at the order's prices and without tax.
 */
export function createInvoiceFromOrder(
  orderId: string,
  input: InvoiceFromSalesOrderInput,
  idempotencyKey: string,
): Promise<ActionResult<ArInvoice>> {
  return callApi(() =>
    sdk.sales.createInvoiceFromSalesOrder({
      id: orderId,
      invoiceFromSalesOrderInput: input,
      idempotencyKey,
    }),
  );
}
