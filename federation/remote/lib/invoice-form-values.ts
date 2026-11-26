import {
  parseDate,
  type ApInvoiceInput,
  type ApInvoiceUpdate,
  type ArInvoiceInput,
  type InvoiceLineInput,
} from "@zerpto/sdk";
import { z } from "zod";
import { type ArInvoiceChanges, isBill, partyIdOf, type AnyInvoice } from "../api/invoices";
import type { Messages } from "../messages";
import { normalizeDecimal, toApiAmount, toApiDecimal } from "./decimal";
import { toDateInput } from "./format";

const text = z.string().trim();

/** Line items of an invoice or a bill. */
function createLinesSchema(t: Messages["validation"]) {
  const quantity = text.refine((value) => {
    const normalized = normalizeDecimal(value);
    return /^\d+(\.\d{1,4})?$/.test(normalized) && /[1-9]/.test(normalized);
  }, t.quantityInvalid);
  const unitPrice = text.refine(
    (value) => /^\d+(\.\d{1,2})?$/.test(normalizeDecimal(value)),
    t.amountInvalid,
  );
  return z
    .array(
      z.object({
        itemId: z.string(),
        description: text.min(1, t.lineDescriptionRequired),
        quantity,
        unitPrice,
        taxRateId: z.string(),
        accountId: z.string(),
        /** Set on bills made from receipts; kept so saving a draft doesn't unlink the line. */
        receiptLineId: z.string(),
        /**
         * The stored line (`invl-`) an invoice edit keeps; empty for a new line. Sent back on
         * PATCH, so a line made from a delivery keeps its source.
         */
        id: z.string(),
        /** Invoices made from deliveries: the line's source, read only. Empty on manual lines. */
        salesOrderId: z.string(),
        deliveryId: z.string(),
        deliveryLineId: z.string(),
      }),
    )
    .min(1, t.linesRequired);
}

export function createInvoiceSchema(t: Messages["validation"]) {
  return z.object({
    partyId: text.min(1, t.partyRequired),
    /** AP only. */
    vendorInvoiceNumber: text,
    invoiceDate: z.string().min(1, t.dateRequired),
    dueDate: z.string(),
    currency: text.regex(/^[A-Z]{3}$/, t.currencyRequired),
    notes: text,
    /** AP only. */
    applyDownPayments: z.boolean(),
    lines: createLinesSchema(t),
  });
}
export type InvoiceValues = z.infer<ReturnType<typeof createInvoiceSchema>>;
export type LineValues = InvoiceValues["lines"][number];

export const blankLine: LineValues = {
  itemId: "",
  description: "",
  quantity: "1",
  unitPrice: "",
  taxRateId: "",
  accountId: "",
  receiptLineId: "",
  id: "",
  salesOrderId: "",
  deliveryId: "",
  deliveryLineId: "",
};

export function emptyInvoice(
  partyId: string,
  currency: string,
  invoiceDate: string,
): InvoiceValues {
  return {
    partyId,
    vendorInvoiceNumber: "",
    invoiceDate,
    dueDate: "",
    currency,
    notes: "",
    applyDownPayments: false,
    lines: [{ ...blankLine }],
  };
}

export function invoiceToValues(invoice: AnyInvoice): InvoiceValues {
  return {
    partyId: partyIdOf(invoice),
    vendorInvoiceNumber: isBill(invoice) ? (invoice.vendorInvoiceNumber ?? "") : "",
    invoiceDate: toDateInput(invoice.invoiceDate),
    dueDate: toDateInput(invoice.dueDate),
    currency: invoice.currency,
    notes: invoice.notes ?? "",
    applyDownPayments: isBill(invoice) ? Boolean(invoice.applyDownPayments) : false,
    lines: invoice.lines.map((line) => ({
      itemId: line.itemId ?? "",
      description: line.description,
      quantity: toApiDecimal(line.quantity),
      unitPrice: line.unitPrice,
      taxRateId: line.taxRateId ?? "",
      accountId: line.accountId,
      receiptLineId: line.receiptLineId ?? "",
      // Only customer invoice lines are kept by id; a bill's lines are always sent anew.
      id: isBill(invoice) ? "" : line.id,
      salesOrderId: ("salesOrderId" in line && line.salesOrderId) || "",
      deliveryId: ("deliveryId" in line && line.deliveryId) || "",
      deliveryLineId: ("deliveryLineId" in line && line.deliveryLineId) || "",
    })),
  };
}

function linesToBody(lines: LineValues[]): InvoiceLineInput[] {
  return lines.map((line) => ({
    itemId: line.itemId || null,
    description: line.description.trim(),
    quantity: toApiDecimal(line.quantity),
    unitPrice: toApiAmount(line.unitPrice),
    taxRateId: line.taxRateId || null,
    // Left out, the API takes the item's account.
    accountId: line.accountId || undefined,
    receiptLineId: line.receiptLineId || undefined,
  }));
}

export function arInvoiceToBody(v: InvoiceValues): ArInvoiceInput {
  return {
    customerId: v.partyId.trim(),
    invoiceDate: parseDate(v.invoiceDate),
    // Left out, the API works it out from the customer's payment terms.
    dueDate: v.dueDate ? parseDate(v.dueDate) : undefined,
    currency: v.currency,
    notes: v.notes || null,
    lines: linesToBody(v.lines),
  };
}

export function apInvoiceToBody(v: InvoiceValues): ApInvoiceInput {
  return {
    vendorId: v.partyId.trim(),
    vendorInvoiceNumber: v.vendorInvoiceNumber || null,
    invoiceDate: parseDate(v.invoiceDate),
    dueDate: v.dueDate ? parseDate(v.dueDate) : undefined,
    currency: v.currency,
    notes: v.notes || null,
    applyDownPayments: v.applyDownPayments,
    lines: linesToBody(v.lines),
  };
}

/** The fields of `after` that differ from `before`; both come from the same `*ToBody`. */
function changed<T extends object>(after: T, before: T): Partial<T> {
  const body: Partial<T> = {};
  for (const key of Object.keys(after) as (keyof T)[]) {
    // Equal bodies serialize equally (dates included): both are built in the same order.
    if (JSON.stringify(after[key]) !== JSON.stringify(before[key])) body[key] = after[key];
  }
  return body;
}

/** A customer invoice change; each line names the stored line it keeps, if any. */
function arInvoiceToChanges(v: InvoiceValues): ArInvoiceChanges {
  const body = arInvoiceToBody(v);
  return {
    ...body,
    lines: body.lines.map((line, index) => ({ ...line, id: v.lines[index].id || undefined })),
  };
}

/**
 * Only what differs from the draft as it was opened, so an untouched field is never sent. `lines`
 * replaces the whole list on the API, so a changed list is sent in full, each kept line with its
 * `id` (otherwise a line made from a delivery would lose its source). The bill's file
 * (`document_id`) is never part of the form, so it is never sent and stays as it is.
 */
export function arInvoiceToUpdate(v: InvoiceValues, original: AnyInvoice): ArInvoiceChanges {
  return changed(arInvoiceToChanges(v), arInvoiceToChanges(invoiceToValues(original)));
}

export function apInvoiceToUpdate(v: InvoiceValues, original: AnyInvoice): ApInvoiceUpdate {
  return changed(apInvoiceToBody(v), apInvoiceToBody(invoiceToValues(original)));
}
