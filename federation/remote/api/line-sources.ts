/**
 * The source fields of a customer invoice line (`ArInvoiceLine` in the spec) and the `id` of a line
 * sent on `PATCH /v1/ar/invoices/{id}` (`ArInvoiceLineInput`). The `@zerpto/sdk` this extension
 * pins predates both: its `InvoiceLine` drops the source fields when it parses a response, and its
 * `InvoiceLineInput` drops `id` when it writes a request. Until the SDK is regenerated, the source
 * fields are read from the raw response and the ids are written into the serialized body here.
 */
import type { ArInvoice, InvoiceLine } from "@zerpto/sdk";

/** Where a line made from a sales order's posted delivery comes from; all null on a manual line. */
export type LineSource = {
  /** `so-` */
  salesOrderId: string | null;
  /** `sol-` */
  salesOrderLineId: string | null;
  /** `dn-` */
  deliveryId: string | null;
  /** `dnl-` */
  deliveryLineId: string | null;
};

export type ArInvoiceLine = InvoiceLine & LineSource;

/** A customer invoice whose lines carry their source. */
export type SourcedArInvoice = Omit<ArInvoice, "lines"> & { lines: ArInvoiceLine[] };

const noSource: LineSource = {
  salesOrderId: null,
  salesOrderLineId: null,
  deliveryId: null,
  deliveryLineId: null,
};

/** Whether the line bills a delivery line: its item is fixed and its quantity capped. */
export function isSourced(line: Partial<LineSource>) {
  return Boolean(line.deliveryLineId);
}

const text = (value: unknown) => (typeof value === "string" ? value : null);

/**
 * `invoice` with the source fields of each line taken from `raw`, the same response's JSON body
 * (`{ data: { lines: [{ id, sales_order_id, … }] } }`). A line the body doesn't describe has none.
 */
export function withLineSources(invoice: ArInvoice, raw: unknown): SourcedArInvoice {
  const rawLines = (raw as { data?: { lines?: unknown } } | null)?.data?.lines;
  const sources = new Map<string, LineSource>();
  if (Array.isArray(rawLines)) {
    for (const line of rawLines as Record<string, unknown>[]) {
      const id = text(line?.id);
      if (!id) continue;
      sources.set(id, {
        salesOrderId: text(line.sales_order_id),
        salesOrderLineId: text(line.sales_order_line_id),
        deliveryId: text(line.delivery_id),
        deliveryLineId: text(line.delivery_line_id),
      });
    }
  }
  return {
    ...invoice,
    lines: invoice.lines.map((line) => ({ ...line, ...(sources.get(line.id) ?? noSource) })),
  };
}

/**
 * Puts each line's `id` back into a serialized `ArInvoiceUpdate` body (snake_case, not yet a
 * string), in order; a line without an id is left as a new line.
 */
export function withLineIds(body: unknown, ids: (string | undefined)[]): unknown {
  if (!body || typeof body !== "object") return body;
  const lines = (body as { lines?: unknown }).lines;
  if (!Array.isArray(lines)) return body;
  return {
    ...body,
    lines: lines.map((line: Record<string, unknown>, index) =>
      ids[index] ? { ...line, id: ids[index] } : line,
    ),
  };
}
