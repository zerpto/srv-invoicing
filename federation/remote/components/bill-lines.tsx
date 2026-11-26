import { ListBulletIcon } from "@heroicons/react/24/outline";
import {
  type Column,
  DataTable,
  DocCard,
  DocFooter,
  type DocTotalRow,
  EmptyState,
} from "@zerpto/ui";
import type { ApInvoice, GoodsReceipt, InvoiceLine, Item, PurchaseOrder } from "@zerpto/sdk";
import { useState } from "react";
import { useAccountLookup, useTaxRateLookup } from "../api/lookups";
import { useHost } from "../host";
import { fromUnits, toUnits } from "../lib/decimal";
import { accountLabel, taxLabel, useFormatMoney, useFormatQuantity } from "../lib/format";
import { staticList, TABLE_BODY } from "../lib/table";

/** A number of another service's document: plain text, its page is not linked yet (see todo.md). */
type Ref = { number: string };

type Row = {
  no: number;
  line: InvoiceLine;
  item: Item | undefined;
  receipt: Ref | undefined;
  order: Ref | undefined;
};

function RefCell({ value }: { value: Ref | undefined }) {
  if (!value) return <span className="text-zinc-400">—</span>;
  return <span className="font-mono text-[12px] whitespace-nowrap">{value.number}</span>;
}

/**
 * The bill's lines, one row each, with the note and totals under them. `receipts` and `orders` are
 * set only when all of them were read; their columns are left out otherwise.
 */
export function BillLines({
  bill,
  items,
  receipts,
  orders,
  owed,
}: {
  bill: ApInvoice;
  items: Map<string, Item>;
  receipts: GoodsReceipt[] | undefined;
  orders: PurchaseOrder[] | undefined;
  /** Posted, and so something is paid or due. */
  owed: boolean;
}) {
  const { t } = useHost();
  const tb = t.bill;
  const td = t.documents;
  const formatMoney = useFormatMoney();
  const formatQuantity = useFormatQuantity();
  const accounts = useAccountLookup();
  const taxRates = useTaxRateLookup();
  const [query, setQuery] = useState("");
  const money = (value: string) => formatMoney(value, bill.currency);

  // Receipt line id to its receipt and purchase order.
  const sources = new Map<string, { receipt: Ref; order: Ref | undefined }>();
  for (const receipt of receipts ?? []) {
    for (const received of receipt.lines) {
      const order = orders?.find((o) => o.lines.some((line) => line.id === received.poLineId));
      sources.set(received.id, {
        receipt: { number: receipt.number },
        order: order && { number: order.number },
      });
    }
  }

  const rows: Row[] = bill.lines.map((line, index) => {
    const source = line.receiptLineId ? sources.get(line.receiptLineId) : undefined;
    return {
      no: index + 1,
      line,
      item: line.itemId ? items.get(line.itemId) : undefined,
      receipt: source?.receipt,
      order: source?.order,
    };
  });
  const wanted = query.trim().toLocaleLowerCase();
  const shown = rows.filter(
    (row) =>
      !wanted ||
      [row.line.description, row.item?.sku, row.receipt?.number, row.order?.number].some((text) =>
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
    {
      id: "account",
      header: tb.account,
      hideBelow: "lg",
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
    ...(rows.some((row) => row.receipt)
      ? [
          {
            id: "receipt",
            header: tb.receipt,
            cell: (row) => <RefCell value={row.receipt} />,
          } satisfies Column<Row>,
        ]
      : []),
    ...(rows.some((row) => row.order)
      ? [
          {
            id: "order",
            header: tb.order,
            hideBelow: "md",
            cell: (row) => <RefCell value={row.order} />,
          } satisfies Column<Row>,
        ]
      : []),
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

  const paid = fromUnits(toUnits(bill.total, 2) - toUnits(bill.amountDue, 2), 2);
  const totals: DocTotalRow[] = [
    { label: td.subtotal, value: money(bill.subtotal) },
    { label: td.taxTotal, value: money(bill.taxTotal) },
    { label: td.total, value: money(bill.total), emphasis: owed ? "total" : "grand" },
    ...(owed
      ? [
          { label: tb.paid, value: money(toUnits(paid, 2) > 0n ? `-${paid}` : paid) },
          { label: td.amountDue, value: money(bill.amountDue), emphasis: "grand" as const },
        ]
      : []),
  ];

  const receiptCount = bill.receiptIds?.length ?? 0;

  return (
    <DocCard
      title={td.lines}
      subtitle={tb.linesSubtitle(bill.lines.length, receiptCount, orders?.length ?? 0)}
      bodyClassName={TABLE_BODY}
    >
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
      {/* The bill has one free-text note: shown as written, not as a bulleted list. */}
      <div className="[&_li]:whitespace-pre-wrap [&_ul]:list-none [&_ul]:pl-0">
        <DocFooter
          notesTitle={bill.notes ? td.notes : ""}
          notes={bill.notes ? [bill.notes] : []}
          totals={totals}
        />
      </div>
    </DocCard>
  );
}
