import { ListBulletIcon } from "@heroicons/react/24/outline";
import {
  type Column,
  DataTable,
  DocCard,
  DocFooter,
  type DocTotalRow,
  EmptyState,
} from "@zerpto/ui";
import type { Delivery, Item, SalesOrder } from "@zerpto/sdk";
import { useState } from "react";
import type { ArInvoiceLine, SourcedArInvoice } from "../api/line-sources";
import { useAccountLookup, useTaxRateLookup } from "../api/lookups";
import { useHost } from "../host";
import { fromUnits, toUnits } from "../lib/decimal";
import { accountLabel, taxLabel, useFormatMoney, useFormatQuantity } from "../lib/format";
import { staticList, TABLE_BODY } from "../lib/table";

/** A number of another service's document: plain text, its page is not linked yet (see todo.md). */
type Ref = { number: string };

type Row = {
  no: number;
  line: ArInvoiceLine;
  item: Item | undefined;
  order: Ref | undefined;
  delivery: Ref | undefined;
};

function RefCell({ value }: { value: Ref | undefined }) {
  if (!value) return <span className="text-zinc-400">—</span>;
  return <span className="font-mono text-[12px] whitespace-nowrap">{value.number}</span>;
}

/** A customer invoice's lines, one row each, with the note and totals under them. */
export function InvoiceLines({
  invoice,
  items,
  orders,
  deliveries,
  owed,
}: {
  invoice: SourcedArInvoice;
  items: Map<string, Item>;
  /** Those that were read, by id; their columns are left out when none was. */
  orders: Map<string, SalesOrder>;
  deliveries: Map<string, Delivery>;
  /** Posted, and so something is paid or due. */
  owed: boolean;
}) {
  const { t } = useHost();
  const ts = t.sales;
  const tb = t.bill;
  const td = t.documents;
  const formatMoney = useFormatMoney();
  const formatQuantity = useFormatQuantity();
  const accounts = useAccountLookup();
  const taxRates = useTaxRateLookup();
  const [query, setQuery] = useState("");
  const money = (value: string) => formatMoney(value, invoice.currency);

  const rows: Row[] = invoice.lines.map((line, index) => {
    const order = line.salesOrderId ? orders.get(line.salesOrderId) : undefined;
    const delivery = line.deliveryId ? deliveries.get(line.deliveryId) : undefined;
    return {
      no: index + 1,
      line,
      item: line.itemId ? items.get(line.itemId) : undefined,
      order: order && { number: order.number },
      delivery: delivery && { number: delivery.number },
    };
  });
  const wanted = query.trim().toLocaleLowerCase();
  const shown = rows.filter(
    (row) =>
      !wanted ||
      [row.line.description, row.item?.sku, row.order?.number, row.delivery?.number].some((text) =>
        text?.toLocaleLowerCase().includes(wanted),
      ),
  );

  const columns: Column<Row>[] = [
    {
      id: "item",
      header: td.item,
      frozen: true,
      cell: (row) => (
        <span className="flex max-w-[22rem] min-w-0 items-baseline gap-2">
          <span className="w-6 shrink-0 text-zinc-400 tabular-nums">{row.no}</span>
          <span
            className="truncate font-medium text-zinc-900 dark:text-white"
            title={row.line.description}
          >
            {row.line.description}
          </span>
          {row.item && (
            <span className="shrink-0 font-mono text-[11px] text-zinc-500 xl:hidden dark:text-zinc-400">
              {row.item.sku}
            </span>
          )}
        </span>
      ),
    },
    ...(rows.some((row) => row.item)
      ? [
          {
            id: "code",
            header: tb.code,
            hideBelow: "xl",
            cell: (row) => (
              <span className="font-mono text-[11px] text-zinc-500 dark:text-zinc-400">
                {row.item?.sku}
              </span>
            ),
          } satisfies Column<Row>,
        ]
      : []),
    ...(rows.some((row) => row.order)
      ? [
          {
            id: "order",
            header: ts.order,
            hideBelow: "lg",
            cell: (row) => <RefCell value={row.order} />,
          } satisfies Column<Row>,
        ]
      : []),
    ...(rows.some((row) => row.delivery)
      ? [
          {
            id: "delivery",
            header: ts.delivery,
            hideBelow: "xl",
            cell: (row) => <RefCell value={row.delivery} />,
          } satisfies Column<Row>,
        ]
      : []),
    {
      id: "account",
      header: tb.account,
      hideBelow: "xl",
      cell: ({ line }) => {
        const account = accounts.byId.get(line.accountId);
        const text = account ? accountLabel(account) : line.accountId;
        return (
          <span className="block max-w-48 truncate text-zinc-500 dark:text-zinc-400" title={text}>
            {text}
          </span>
        );
      },
    },
    {
      id: "qty",
      header: td.quantity,
      align: "right",
      cell: ({ line, item }) => (
        <>
          <span className="text-zinc-900 dark:text-white">{formatQuantity(line.quantity)}</span>
          {item?.unit && <span className="text-zinc-500 dark:text-zinc-400"> {item.unit}</span>}
        </>
      ),
    },
    {
      id: "price",
      header: td.unitPrice,
      align: "right",
      hideBelow: "md",
      cell: ({ line }) => money(line.unitPrice),
    },
    ...(rows.some((row) => row.line.taxRateId)
      ? [
          {
            id: "tax",
            header: td.tax,
            hideBelow: "md",
            cell: ({ line }) => {
              const rate = line.taxRateId ? taxRates.byId.get(line.taxRateId) : undefined;
              return rate ? taxLabel(rate) : line.taxRateId ? t.common.unknown : "—";
            },
          } satisfies Column<Row>,
        ]
      : []),
    {
      id: "amount",
      header: td.amount,
      align: "right",
      cell: ({ line }) => (
        <span className="font-medium text-zinc-900 dark:text-white">
          {money(line.lineSubtotal)}
        </span>
      ),
    },
  ];

  const paid = fromUnits(toUnits(invoice.total, 2) - toUnits(invoice.amountDue, 2), 2);
  const totals: DocTotalRow[] = [
    { label: td.subtotal, value: money(invoice.subtotal) },
    { label: td.taxTotal, value: money(invoice.taxTotal) },
    { label: td.total, value: money(invoice.total), emphasis: owed ? "total" : "grand" },
    ...(owed
      ? [
          { label: tb.paid, value: money(paid) },
          { label: td.amountDue, value: money(invoice.amountDue), emphasis: "grand" as const },
        ]
      : []),
  ];

  return (
    <DocCard title={ts.items} subtitle={ts.lineCount(rows.length)} bodyClassName={TABLE_BODY}>
      <DataTable
        list={staticList(shown)}
        columns={columns}
        rowKey={(row) => row.line.id}
        empty={<EmptyState icon={ListBulletIcon} title={tb.noLines} />}
        filtered={wanted !== ""}
        isSearchable
        searchValue={query}
        onSearchChange={setQuery}
        searchPlaceholder={tb.search}
        searchLabel={tb.search}
      />
      {/* The invoice has one free-text note: shown as written, not as a bulleted list. */}
      <div className="[&_li]:whitespace-pre-wrap [&_ul]:list-none [&_ul]:pl-0">
        <DocFooter notesTitle={td.notes} notes={[invoice.notes || ts.noNotes]} totals={totals} />
      </div>
    </DocCard>
  );
}
