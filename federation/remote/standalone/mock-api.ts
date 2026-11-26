import type { ExtensionApiFetch } from "@zerpto/ui/extension";
import { fromUnits, lineAmount, toUnits } from "../lib/decimal";

/**
 * Stands in for the platform API: customer invoices and vendor bills kept in memory (lost on
 * reload), with the lookups the screens use (customers, vendors, items, accounts, tax rates,
 * currencies, the tenant) and the records of other services around them: a sales order with its
 * deliveries and a customer payment; purchase orders with their goods receipts and a vendor
 * payment. Everything else is answered `404`. Add canned answers here with each new call.
 */

const uuid = (n: number) => `00000000-0000-7000-8000-${String(n).padStart(12, "0")}`;

const json = (status: number, body: unknown) =>
  new Response(JSON.stringify(body), { status, headers: { "Content-Type": "application/json" } });

const ok = (data: unknown, status = 200) => json(status, { data, meta: {} });

const fail = (status: number, message: string, field?: string) =>
  json(status, {
    error: {
      message,
      request_id: "mock",
      ...(field && { details: [{ field, message }] }),
    },
  });

function page<T>(rows: T[], params: URLSearchParams) {
  const perPage = Number(params.get("per_page")) || 25;
  const number = Number(params.get("page")) || 1;
  return json(200, {
    data: rows.slice((number - 1) * perPage, number * perPage),
    meta: {
      pagination: {
        page: number,
        per_page: perPage,
        total_items: rows.length,
        total_pages: Math.max(1, Math.ceil(rows.length / perPage)),
        self: "",
        first: null,
        prev: null,
        next: null,
        last: null,
      },
    },
  });
}

const party = (prefix: string, n: number, code: string, name: string, terms = 30) => ({
  id: `${prefix}-${uuid(n)}`,
  code,
  name,
  email: null,
  phone: null,
  tax_id: null,
  payment_terms_days: terms,
  status: "active",
  created_at: "2026-09-01T02:00:00Z",
});

const CUSTOMERS = [
  party("cus", 1, "C-001", "PT Maju Jaya"),
  party("cus", 2, "C-002", "CV Sinar Abadi", 14),
];
const VENDORS = [
  {
    ...party("vnd", 1, "V-001", "PT Kertas Nusantara"),
    email: "tagihan@kertasnusantara.example",
    phone: "+62 21 5550 1234",
    tax_id: "01.234.567.8-901.000",
    address: { line1: "Jl. Industri Raya 8", province: "DKI Jakarta", country: "ID" },
  },
  party("vnd", 2, "V-002", "PT Gedung Sentosa", 0),
];

const account = (n: number, code: string, name: string, type: string) => ({
  id: `acc-${uuid(n)}`,
  code,
  name,
  type,
  is_postable: true,
  normal_balance: type === "revenue" ? "credit" : "debit",
  status: "active",
});

const ACCOUNTS = [
  account(1, "4-1000", "Penjualan", "revenue"),
  account(2, "4-2000", "Pendapatan jasa", "revenue"),
  account(3, "5-1000", "Pembelian", "expense"),
  account(4, "6-1100", "Beban sewa", "expense"),
];

const TAX_RATES = [
  {
    id: `tax-${uuid(1)}`,
    code: "PPN11",
    name: "PPN 11%",
    rate: "11",
    type: "sales",
    account_id: ACCOUNTS[0].id,
    status: "active",
  },
];

const ITEMS = [
  {
    id: `itm-${uuid(1)}`,
    sku: "KRT-A4-80",
    name: "Kertas A4 80 gsm (rim)",
    type: "goods",
    unit: "rim",
    units: [],
    sales_price: { amount: "65000.00", currency: "IDR" },
    purchase_price: { amount: "52000.00", currency: "IDR" },
    sales_account_id: ACCOUNTS[0].id,
    purchase_account_id: ACCOUNTS[2].id,
    tax_rate_id: TAX_RATES[0].id,
    status: "active",
  },
  {
    id: `itm-${uuid(2)}`,
    sku: "JSA-INSTAL",
    name: "Jasa instalasi",
    type: "service",
    unit: "hour",
    units: [],
    sales_price: { amount: "150000.00", currency: "IDR" },
    sales_account_id: ACCOUNTS[1].id,
    status: "active",
  },
];

const CURRENCIES = [
  { code: "IDR", name: "Indonesian Rupiah", decimals: 2 },
  { code: "USD", name: "US Dollar", decimals: 2 },
  { code: "SGD", name: "Singapore Dollar", decimals: 2 },
];

type LineInput = {
  /** Customer invoice edits: the stored line (`invl-`) to keep. */
  id?: string;
  item_id?: string | null;
  receipt_line_id?: string | null;
  description: string;
  quantity: string;
  unit_price: string;
  tax_rate_id?: string | null;
  account_id?: string;
};

type Doc = Record<string, unknown> & {
  id: string;
  number: string;
  status: "draft" | "posted" | "partially_paid" | "paid" | "void";
  due_date: string;
  lines: Record<string, unknown>[];
  amount_due: string;
  journal_entry_id: string | null;
  created_at: string;
  updated_at: string;
};

const addDays = (date: string, days: number) => {
  const next = new Date(`${date}T00:00:00Z`);
  next.setUTCDate(next.getUTCDate() + days);
  return next.toISOString().slice(0, 10);
};

/**
 * The delivered quantity of each customer invoice line made from a delivery, by line id. The
 * service keeps it on the line; it is not part of the API's answer.
 */
const delivered = new Map<string, string>();

const SOURCE_FIELDS = [
  "sales_order_id",
  "sales_order_line_id",
  "delivery_id",
  "delivery_line_id",
] as const;

/**
 * What the service checks of the lines an invoice edit keeps by `id`: each is a line of the
 * invoice, sent once; a line made from a delivery keeps its item and bills no more than was
 * delivered. `null` when the lines are fine.
 */
function refuseKept(lines: LineInput[], existing: Doc | undefined): Response | null {
  const seen = new Set<string>();
  for (const line of lines) {
    if (!line.id) continue;
    const stored = existing?.lines.find((other) => other.id === line.id);
    if (!stored || seen.has(line.id)) {
      return fail(422, "A line is not a line of this invoice.", "lines");
    }
    seen.add(line.id);
    const cap = delivered.get(line.id);
    if (!stored.delivery_line_id || cap === undefined) continue;
    if ((line.item_id ?? null) !== stored.item_id) {
      return fail(422, "The item of a line made from a delivery cannot change.", "lines");
    }
    if (toUnits(line.quantity, 4) > toUnits(cap, 4)) {
      return fail(422, "A line made from a delivery cannot bill more than was delivered.", "lines");
    }
  }
  return null;
}

/**
 * What the service does on save: account defaults, line and document totals. A customer invoice
 * line kept by `id` keeps its id and source; any other line is new, without a source.
 */
function priced(kind: "ar" | "ap", lines: LineInput[], existing?: Doc) {
  let subtotal = 0n;
  let tax = 0n;
  const out = lines.map((line) => {
    const kept =
      kind === "ar" && line.id ? existing?.lines.find((other) => other.id === line.id) : undefined;
    const item = ITEMS.find((other) => other.id === line.item_id);
    const accountId =
      line.account_id ||
      (kind === "ar" ? item?.sales_account_id : item?.purchase_account_id) ||
      null;
    const amount = lineAmount({ quantity: line.quantity, unitPrice: line.unit_price });
    const rate = TAX_RATES.find((other) => other.id === line.tax_rate_id);
    const lineTax = rate ? (amount * toUnits(rate.rate, 0) + 50n) / 100n : 0n;
    subtotal += amount;
    tax += lineTax;
    return {
      id:
        (kept?.id as string | undefined) ??
        `${kind === "ar" ? "invl" : "bll"}-${crypto.randomUUID()}`,
      ...(kind === "ar" &&
        Object.fromEntries(SOURCE_FIELDS.map((field) => [field, kept?.[field] ?? null]))),
      item_id: line.item_id ?? null,
      receipt_line_id: line.receipt_line_id ?? null,
      description: line.description,
      quantity: line.quantity,
      unit_price: line.unit_price,
      tax_rate_id: line.tax_rate_id ?? null,
      account_id: accountId,
      line_subtotal: fromUnits(amount, 2),
      line_tax: fromUnits(lineTax, 2),
      line_total: fromUnits(amount + lineTax, 2),
    };
  });
  if (out.some((line) => !line.account_id)) return null;
  return {
    lines: out,
    subtotal: fromUnits(subtotal, 2),
    tax_total: fromUnits(tax, 2),
    total: fromUnits(subtotal + tax, 2),
  };
}

/** What other services hold of the chain behind the bills made from receipts. */
const orderLine = (n: number, quantity: string) => ({
  id: `pol-${uuid(n)}`,
  item_id: ITEMS[0].id,
  description: "Kertas A4 80 gsm (rim)",
  quantity,
  unit_price: "52000.00",
  tax_rate_id: null,
  account_id: ACCOUNTS[2].id,
});
const purchaseOrder = (
  n: number,
  number: string,
  date: string,
  lines: ReturnType<typeof orderLine>[],
) => ({
  id: `po-${uuid(n)}`,
  number,
  vendor_id: VENDORS[0].id,
  status: "partially_received",
  order_date: date,
  currency: "IDR",
  lines,
  total: "7800000.00",
});
const ORDERS = [
  purchaseOrder(1, "PO-2026-00012", "2026-11-10", [orderLine(1, "100.00"), orderLine(2, "50.00")]),
  purchaseOrder(2, "PO-2026-00015", "2026-11-28", [orderLine(3, "80.00")]),
];
const goodsReceipt = (n: number, number: string, date: string, order: number, first: number) => ({
  id: `gr-${uuid(n)}`,
  number,
  purchase_order_ids: [ORDERS[order].id],
  vendor_id: VENDORS[0].id,
  warehouse_id: `whs-${uuid(1)}`,
  received_date: date,
  status: "posted",
  billing_status: "unbilled",
  lines: ORDERS[order].lines.map((line, index) => ({
    id: `grl-${uuid(first + index)}`,
    po_line_id: line.id,
    item_id: line.item_id,
    quantity: index === 0 ? "60.00" : "40.00",
  })),
  delivery_note: null,
  evidences: [],
});
const RECEIPTS = [
  goodsReceipt(1, "GR-2026-00007", "2026-11-18", 0, 1),
  // Not billed yet: pick it on a new bill, or open `/invoicing/bills/new?source=gr-…`.
  goodsReceipt(2, "GR-2026-00009", "2026-12-04", 1, 3),
];
const PAYMENTS: Record<string, unknown>[] = [];

/** The chain behind the invoices made from deliveries. */
const SALES_ORDERS = [
  {
    id: `so-${uuid(1)}`,
    number: "SO-2026-00021",
    customer_id: CUSTOMERS[0].id,
    status: "partially_delivered",
    order_date: "2026-11-24",
    currency: "IDR",
    lines: [
      {
        id: `sol-${uuid(1)}`,
        item_id: ITEMS[0].id,
        description: "Kertas A4 80 gsm (rim)",
        quantity: "100.00",
        unit_price: "65000.00",
        account_id: ACCOUNTS[0].id,
      },
    ],
    total: "6500000.00",
  },
];
const delivery = (n: number, number: string, date: string, quantity: string) => ({
  id: `dn-${uuid(n)}`,
  number,
  sales_order_id: SALES_ORDERS[0].id,
  delivery_date: date,
  status: "posted",
  lines: [{ id: `dnl-${uuid(n)}`, so_line_id: `sol-${uuid(1)}`, item_id: ITEMS[0].id, quantity }],
});
const DELIVERIES = [
  delivery(1, "DN-2026-00031", "2026-12-04", "40.00"),
  // Not invoiced yet: choose it on a new invoice from deliveries.
  delivery(2, "DN-2026-00034", "2026-12-09", "25.00"),
  delivery(3, "DN-2026-00032", "2026-12-04", "10.00"),
];
const CUSTOMER_PAYMENTS: Record<string, unknown>[] = [];

/** The receipts a bill covers and its three-way match, as the service answers them. */
function matched(lines: LineInput[]) {
  const receiptIds = new Set<string>();
  let compared = false;
  let exceeds = false;
  for (const line of lines) {
    if (!line.receipt_line_id) continue;
    compared = true;
    const receipt = RECEIPTS.find((other) =>
      other.lines.some((entry) => entry.id === line.receipt_line_id),
    );
    const received = receipt?.lines.find((entry) => entry.id === line.receipt_line_id);
    const ordered = ORDERS.flatMap((order) => order.lines).find(
      (entry) => entry.id === received?.po_line_id,
    );
    if (receipt) receiptIds.add(receipt.id);
    exceeds ||=
      !received ||
      !ordered ||
      toUnits(line.quantity, 4) > toUnits(received.quantity, 4) ||
      toUnits(line.unit_price, 4) !== toUnits(ordered.unit_price, 4);
  }
  return {
    receipt_ids: [...receiptIds],
    match_status: !compared ? "not_applicable" : exceeds ? "exceeds_tolerance" : "matched",
  };
}

const stores: Record<"ar" | "ap", Doc[]> = { ar: [], ap: [] };
let counters = { ar: 44, ap: 30 };

function build(kind: "ar" | "ap", body: Record<string, unknown>, existing?: Doc): Response | Doc {
  const partyKey = kind === "ar" ? "customer_id" : "vendor_id";
  const parties = kind === "ar" ? CUSTOMERS : VENDORS;
  const merged = { ...existing, ...body } as Record<string, unknown>;
  const found = parties.find((other) => other.id === merged[partyKey]);
  if (!found) {
    return fail(
      422,
      kind === "ar" ? "This customer does not exist." : "This vendor does not exist.",
      partyKey,
    );
  }
  const lines = (body.lines as LineInput[] | undefined) ?? undefined;
  if (lines && kind === "ar") {
    const refused = refuseKept(lines, existing);
    if (refused) return refused;
  }
  const totals = lines
    ? priced(kind, lines, existing)
    : {
        lines: existing?.lines,
        subtotal: existing?.subtotal,
        tax_total: existing?.tax_total,
        total: existing?.total,
      };
  if (!totals) {
    return fail(
      422,
      "A line needs an active account that accepts postings, or an item that has one.",
      "lines",
    );
  }
  const invoiceDate = String(merged.invoice_date);
  const now = new Date().toISOString();
  counters = existing ? counters : { ...counters, [kind]: counters[kind] + 1 };
  return {
    ...(existing ?? {}),
    ...body,
    id: existing?.id ?? `${kind === "ar" ? "inv" : "bil"}-${crypto.randomUUID()}`,
    number:
      existing?.number ??
      `${kind === "ar" ? "INV" : "AP"}-2026-${String(counters[kind]).padStart(5, "0")}`,
    status: existing?.status ?? "draft",
    invoice_date: invoiceDate,
    due_date:
      (body.due_date as string | undefined) ??
      existing?.due_date ??
      addDays(invoiceDate, found.payment_terms_days),
    notes: merged.notes ?? null,
    ...totals,
    lines: totals.lines ?? [],
    amount_due: String(totals.total),
    journal_entry_id: null,
    ...(kind === "ap" && {
      vendor_invoice_number: merged.vendor_invoice_number ?? null,
      ...matched((totals.lines ?? []) as unknown as LineInput[]),
      document_id: merged.document_id ?? null,
      apply_down_payments: Boolean(merged.apply_down_payments),
    }),
    created_at: existing?.created_at ?? now,
    updated_at: now,
  } as Doc;
}

function seed() {
  const ar = build("ar", {
    customer_id: CUSTOMERS[0].id,
    invoice_date: "2026-10-18",
    currency: "IDR",
    notes: "Pembayaran ke rekening BCA 123-456-7890 a.n. PT Contoh.",
    lines: [
      {
        item_id: ITEMS[0].id,
        description: "Kertas A4 80 gsm (rim)",
        quantity: "30",
        unit_price: "65000.00",
        tax_rate_id: TAX_RATES[0].id,
      },
    ],
  }) as Doc;
  ar.status = "partially_paid";
  ar.amount_due = "1164500.00";
  ar.journal_entry_id = `je-${uuid(1)}`;
  const arDraft = build("ar", {
    customer_id: CUSTOMERS[1].id,
    invoice_date: "2026-12-01",
    currency: "IDR",
    lines: [
      {
        item_id: ITEMS[1].id,
        description: "Jasa instalasi",
        quantity: "4",
        unit_price: "150000.00",
      },
    ],
  }) as Doc;
  // A draft made from a sales order's posted deliveries (`POST /v1/sales/orders/{id}/invoice`): its
  // first two lines each bill a delivery line, the last was added by hand.
  const fromOrder = build("ar", {
    customer_id: CUSTOMERS[0].id,
    invoice_date: "2026-12-05",
    currency: "IDR",
    lines: [
      {
        item_id: ITEMS[0].id,
        description: "Kertas A4 80 gsm (rim)",
        quantity: "40.00",
        unit_price: "65000.00",
        account_id: ACCOUNTS[0].id,
      },
      {
        item_id: ITEMS[0].id,
        description: "Kertas A4 80 gsm (rim)",
        quantity: "10.00",
        unit_price: "65000.00",
        account_id: ACCOUNTS[0].id,
      },
      {
        description: "Ongkos kirim",
        quantity: "1",
        unit_price: "150000.00",
        account_id: ACCOUNTS[1].id,
      },
    ],
  }) as Doc;
  Object.assign(fromOrder.lines[0], {
    sales_order_id: `so-${uuid(1)}`,
    sales_order_line_id: `sol-${uuid(1)}`,
    delivery_id: `dn-${uuid(1)}`,
    delivery_line_id: `dnl-${uuid(1)}`,
  });
  delivered.set(String(fromOrder.lines[0].id), "40.00");
  Object.assign(fromOrder.lines[1], {
    sales_order_id: `so-${uuid(1)}`,
    sales_order_line_id: `sol-${uuid(1)}`,
    delivery_id: `dn-${uuid(3)}`,
    delivery_line_id: `dnl-${uuid(3)}`,
  });
  delivered.set(String(fromOrder.lines[1].id), "10.00");
  CUSTOMER_PAYMENTS.push({
    id: `pay-${uuid(1)}`,
    customer_id: CUSTOMERS[0].id,
    payment_date: "2026-11-02",
    status: "posted",
    currency: "IDR",
    amount: "1000000.00",
    method: "bank_transfer",
    reference: "TRF-0211-0007",
    allocations: [{ invoice_id: ar.id, amount: "1000000.00" }],
  });
  const ap = build("ap", {
    vendor_id: VENDORS[1].id,
    vendor_invoice_number: "KW/2026/11/044",
    invoice_date: "2026-11-01",
    currency: "IDR",
    notes: "Sewa kantor November 2026",
    lines: [
      {
        description: "Sewa kantor Jakarta, November 2026",
        quantity: "1",
        unit_price: "15000000.00",
        tax_rate_id: TAX_RATES[0].id,
        account_id: ACCOUNTS[3].id,
      },
    ],
  }) as Doc;
  ap.status = "posted";
  ap.journal_entry_id = `je-${uuid(2)}`;
  // A bill of a posted receipt, with a down payment on its order applied to it.
  const received = build("ap", {
    vendor_id: VENDORS[0].id,
    vendor_invoice_number: "KN-8812/XI/2026",
    invoice_date: "2026-11-20",
    currency: "IDR",
    apply_down_payments: true,
    lines: RECEIPTS[0].lines.map((line) => ({
      item_id: line.item_id,
      receipt_line_id: line.id,
      description: "Kertas A4 80 gsm (rim)",
      quantity: line.quantity,
      unit_price: "52000.00",
    })),
  }) as Doc;
  Object.assign(received, {
    status: "partially_paid",
    amount_due: "3200000.00",
    journal_entry_id: `je-${uuid(3)}`,
  });
  PAYMENTS.push({
    id: `apy-${uuid(1)}`,
    vendor_id: VENDORS[0].id,
    payment_date: "2026-11-12",
    status: "posted",
    currency: "IDR",
    amount: "2000000.00",
    method: "bank_transfer",
    reference: "TRF-1112-0042",
    paid_via: {},
    allocations: [{ invoice_id: received.id, amount: "2000000.00" }],
    purchase_order_id: ORDERS[0].id,
  });
  const apDraft = build("ap", {
    vendor_id: VENDORS[0].id,
    invoice_date: "2026-12-08",
    currency: "IDR",
    lines: [
      {
        item_id: ITEMS[0].id,
        description: "Kertas A4 80 gsm (rim)",
        quantity: "10",
        unit_price: "52000.00",
      },
    ],
  }) as Doc;
  stores.ar.push(ar, arDraft, fromOrder);
  stores.ap.push(ap, received, apDraft);
}
seed();

/** The list's link filters: a line from that sales order, delivery, purchase order or receipt. */
function linkedTo(doc: Doc, params: URLSearchParams) {
  const receiptOf = (lineId: unknown) =>
    RECEIPTS.find((receipt) => receipt.lines.some((line) => line.id === lineId));
  const has = (name: string, matches: (line: Doc["lines"][number], id: string) => boolean) => {
    const id = params.get(name);
    return id === null || doc.lines.some((line) => matches(line, id));
  };
  return (
    has("sales_order_id", (line, id) => line.sales_order_id === id) &&
    has("delivery_id", (line, id) => line.delivery_id === id) &&
    has("goods_receipt_id", (line, id) => receiptOf(line.receipt_line_id)?.id === id) &&
    has("purchase_order_id", (line, id) =>
      Boolean(receiptOf(line.receipt_line_id)?.purchase_order_ids.includes(id)),
    )
  );
}

function invoices(
  kind: "ar" | "ap",
  method: string,
  url: URL,
  id: string | undefined,
  action: string | undefined,
  body: Record<string, unknown>,
) {
  const store = stores[kind];
  if (!id) {
    if (method === "GET") {
      const status = url.searchParams.get("status");
      const partyId = url.searchParams.get(kind === "ar" ? "customer_id" : "vendor_id");
      const dueBefore = url.searchParams.get("due_before");
      const sort = url.searchParams.get("sort") ?? "-created_at";
      const field = sort.replace(/^-/, "");
      const rows = store
        .filter(
          (doc) =>
            (!status || doc.status === status) &&
            (!partyId || doc[kind === "ar" ? "customer_id" : "vendor_id"] === partyId) &&
            (!dueBefore || doc.due_date <= dueBefore) &&
            linkedTo(doc, url.searchParams),
        )
        .sort(
          (a, b) =>
            String(a[field]).localeCompare(String(b[field])) * (sort.startsWith("-") ? -1 : 1),
        );
      return page(rows, url.searchParams);
    }
    if (method === "POST") {
      const created = build(kind, body);
      if (created instanceof Response) return created;
      store.push(created);
      return ok(created, 201);
    }
  }
  const index = store.findIndex((doc) => doc.id === id);
  if (index < 0) return fail(404, "No such invoice.");
  const doc = store[index];
  if (!action) {
    if (method === "GET") return ok(doc);
    if (method === "PATCH") {
      if (doc.status !== "draft") return fail(409, "Only a draft invoice can be edited.");
      const updated = build(kind, body, doc);
      if (updated instanceof Response) return updated;
      store[index] = updated;
      return ok(updated);
    }
  }
  if (method === "POST" && action === "confirm") {
    if (doc.status !== "draft") return fail(409, "Only a draft can be posted.");
    doc.status = "posted";
    doc.journal_entry_id = `je-${crypto.randomUUID()}`;
    doc.updated_at = new Date().toISOString();
    return ok(doc);
  }
  if (method === "POST" && action === "void") {
    if (doc.status !== "posted") {
      return fail(409, "Only a posted invoice without allocated payments can be voided.");
    }
    doc.status = "void";
    doc.amount_due = "0.00";
    doc.updated_at = new Date().toISOString();
    return ok(doc);
  }
  return fail(404, "Not mocked");
}

/** POST /v1/sales/orders/{id}/invoice: the chosen deliveries' lines no invoice holds yet. */
function invoiceFromOrder(orderId: string, body: Record<string, unknown>) {
  const order = SALES_ORDERS.find((other) => other.id === orderId);
  if (!order) return fail(404, "No such sales order.");
  const held = new Set(
    stores.ar
      .filter((doc) => doc.status !== "void")
      .flatMap((doc) => doc.lines)
      .map((line) => line.delivery_line_id),
  );
  const ids = body.delivery_ids as string[] | undefined;
  const open = DELIVERIES.filter(
    (entry) => entry.sales_order_id === order.id && (!ids?.length || ids.includes(entry.id)),
  ).flatMap((entry) =>
    entry.lines.filter((line) => !held.has(line.id)).map((line) => ({ entry, line })),
  );
  if (open.length === 0) return fail(422, "There is nothing left to invoice.", "delivery_ids");
  const created = build("ar", {
    customer_id: order.customer_id,
    invoice_date: body.invoice_date ?? new Date().toISOString().slice(0, 10),
    ...(body.due_date ? { due_date: body.due_date } : {}),
    currency: order.currency,
    lines: open.map(({ line }) => {
      const ordered = order.lines.find((other) => other.id === line.so_line_id)!;
      return {
        item_id: ordered.item_id,
        description: ordered.description,
        quantity: line.quantity,
        unit_price: ordered.unit_price,
        account_id: ordered.account_id,
      };
    }),
  });
  if (created instanceof Response) return created;
  open.forEach(({ entry, line }, index) => {
    Object.assign(created.lines[index], {
      sales_order_id: order.id,
      sales_order_line_id: line.so_line_id,
      delivery_id: entry.id,
      delivery_line_id: line.id,
    });
    delivered.set(String(created.lines[index].id), line.quantity);
  });
  stores.ar.push(created);
  return ok(created, 201);
}

function lookup<T extends { id: string; status?: string }>(
  rows: T[],
  url: URL,
  id: string | undefined,
  text: (row: T) => string,
) {
  if (id) {
    const found = rows.find((row) => row.id === id);
    return found ? ok(found) : fail(404, "Not found.");
  }
  const status = url.searchParams.get("status");
  const q = url.searchParams.get("q")?.toLowerCase() ?? "";
  return page(
    rows.filter((row) => (!status || row.status === status) && text(row).toLowerCase().includes(q)),
    url.searchParams,
  );
}

export const mockApiFetch: ExtensionApiFetch = async (path, init) => {
  const url = new URL(path, window.location.origin);
  const method = init?.method ?? "GET";
  const body = typeof init?.body === "string" ? JSON.parse(init.body) : {};
  // `/v1/{area}/{resource}/{id}/{action}`
  const [, area, resource, id, action] = url.pathname
    .split("/")
    .filter(Boolean)
    .map(decodeURIComponent);

  if ((area === "ar" || area === "ap") && resource === "invoices") {
    return invoices(area, method, url, id, action, body);
  }
  const query = (name: string) => url.searchParams.get(name);
  if (area === "sales" && resource === "orders") {
    if (action === "invoice" && method === "POST") return invoiceFromOrder(id, body);
    if (method === "GET") {
      const rows = SALES_ORDERS.filter(
        (order) => !query("customer_id") || order.customer_id === query("customer_id"),
      );
      return lookup(rows, url, id, (row) => row.number);
    }
  }
  if (url.pathname === "/v1/sales/deliveries" && method === "GET") {
    return page(
      DELIVERIES.filter(
        (entry) =>
          (!query("sales_order_id") || entry.sales_order_id === query("sales_order_id")) &&
          (!query("status") || entry.status === query("status")),
      ),
      url.searchParams,
    );
  }
  if (area === "purchasing" && resource === "receipts" && method === "GET") {
    const rows = RECEIPTS.filter(
      (receipt) => !query("vendor_id") || receipt.vendor_id === query("vendor_id"),
    );
    return lookup(rows, url, id, (row) => row.number);
  }
  if (area === "purchasing" && resource === "orders" && method === "GET") {
    const found = ORDERS.find((order) => order.id === id);
    return found ? ok(found) : fail(404, "Not found.");
  }
  if (url.pathname === "/v1/ar/payments" && method === "GET") {
    return page(
      CUSTOMER_PAYMENTS.filter((payment) => payment.customer_id === query("customer_id")),
      url.searchParams,
    );
  }
  if (url.pathname === "/v1/ap/payments" && method === "GET") {
    return page(
      PAYMENTS.filter((payment) => payment.vendor_id === query("vendor_id")),
      url.searchParams,
    );
  }
  if (url.pathname === "/v1/purchasing/settings" && method === "GET") {
    return ok({ quantity_tolerance_percent: "2.00", price_tolerance_percent: "2.00" });
  }
  if (area === "reports" && /^(customer|vendor)-summaries$/.test(resource ?? "")) {
    const ids = (query("customer_ids") ?? query("vendor_ids") ?? "").split(",").filter(Boolean);
    return ok({
      as_of: "2026-12-12",
      currency: "IDR",
      rows: ids.map((party_id, index) => ({
        party_id,
        unpaid_amount: String(index * 2_500_000),
        unpaid_count: index,
        overdue_amount: index % 2 === 1 ? "1000000.00" : "0.00",
        overdue_count: index % 2,
        oldest_overdue: null,
        unapplied_amount: "0.00",
        average_days_to_pay: null,
      })),
    });
  }
  if (url.pathname === "/v1/purchasing/invoice-documents" && method === "POST") {
    return ok(
      {
        id: `doc-${uuid(900)}`,
        filename: "vendor-invoice.pdf",
        content_type: "application/pdf",
        size: 120_000,
        status: "unused",
        bill_id: null,
        created_at: "2026-12-12T03:00:00Z",
      },
      201,
    );
  }
  if (area === "partner" && resource === "customers" && method === "GET") {
    return lookup(CUSTOMERS, url, id, (row) => `${row.code} ${row.name}`);
  }
  if (area === "partner" && resource === "vendors" && method === "GET") {
    return lookup(VENDORS, url, id, (row) => `${row.code} ${row.name}`);
  }
  if (area === "catalog" && resource === "items" && method === "GET") {
    return lookup(ITEMS, url, id, (row) => `${row.sku} ${row.name}`);
  }
  if (url.pathname === "/v1/accounting/accounts" && method === "GET") {
    return page(ACCOUNTS, url.searchParams);
  }
  if (url.pathname === "/v1/tax-rates" && method === "GET") {
    return page(TAX_RATES, url.searchParams);
  }
  if (url.pathname === "/v1/ref/currencies" && method === "GET") {
    return ok(CURRENCIES);
  }
  if (url.pathname === "/v1/iam/tenant" && method === "GET") {
    return ok({
      id: `ten-${uuid(1)}`,
      name: "PT Contoh",
      base_currency: "IDR",
      timezone: "Asia/Jakarta",
      completeness: "complex",
    });
  }

  return fail(404, "Not mocked");
};
