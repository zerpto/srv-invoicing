import { DocAside, DocAsideSection, FactRows } from "@zerpto/ui";
import type { ApInvoice, GoodsReceipt, PurchaseOrder } from "@zerpto/sdk";
import { useParty } from "../api/lookups";
import { useHost } from "../host";
import { useFormatDay } from "../lib/format";

/** Documents by number, each with its date. Keyed by id: `FactRows` keys by label. */
function RefList({ rows }: { rows: { id: string; ref: React.ReactNode; date?: string }[] }) {
  return (
    <ul className="space-y-1.5 text-sm">
      {rows.map((row) => (
        <li key={row.id} className="flex justify-between gap-4">
          <span className="min-w-0 break-all">{row.ref}</span>
          {row.date && (
            <span className="shrink-0 text-zinc-500 dark:text-zinc-400">{row.date}</span>
          )}
        </li>
      ))}
    </ul>
  );
}

/** Reference facts: the vendor's own invoice, dates, the journal entry, where the lines came from. */
export function BillAbout({
  bill,
  receipts,
  orders,
}: {
  bill: ApInvoice;
  /** What has been read of the bill's receipts, by id; the others show as their id. */
  receipts: Map<string, GoodsReceipt>;
  orders: PurchaseOrder[] | undefined;
}) {
  const { t } = useHost();
  const tb = t.bill;
  const td = t.documents;
  const formatDay = useFormatDay();
  const terms = useParty("ap", bill.vendorId).data?.paymentTermsDays;
  const receiptIds = bill.receiptIds ?? [];

  const vendorInvoice: [string, React.ReactNode][] = [
    ...(bill.vendorInvoiceNumber
      ? [
          [
            tb.invoiceNumber,
            <span key="number" className="font-mono break-all">
              {bill.vendorInvoiceNumber}
            </span>,
          ] as [string, React.ReactNode],
        ]
      : []),
    ...(bill.documentId ? [[tb.file, td.invoiceFileAttached] as [string, React.ReactNode]] : []),
  ];

  return (
    <DocAside title={tb.about}>
      {vendorInvoice.length > 0 && (
        <DocAsideSection title={tb.vendorInvoice}>
          <FactRows rows={vendorInvoice} />
        </DocAsideSection>
      )}
      <DocAsideSection title={tb.dates}>
        <FactRows
          rows={[
            [tb.billDate, formatDay(bill.invoiceDate)],
            [td.dueDateLabel, formatDay(bill.dueDate)],
            ...(typeof terms === "number"
              ? [[t.party.paymentTerms, t.party.days(terms)] as [string, React.ReactNode]]
              : []),
          ]}
        />
      </DocAsideSection>
      <DocAsideSection title={tb.accounting}>
        <FactRows
          rows={[
            [td.currency, bill.currency],
            ...(bill.applyDownPayments
              ? [[td.downPaymentsApplied, t.common.yes] as [string, React.ReactNode]]
              : []),
          ]}
        />
        {bill.journalEntryId && (
          <div className="mt-1.5 text-sm">
            <p className="text-zinc-500 dark:text-zinc-400">{td.journalEntry}</p>
            <p className="font-mono text-xs break-all text-zinc-900 dark:text-white">
              {bill.journalEntryId}
            </p>
          </div>
        )}
      </DocAsideSection>
      {receiptIds.length > 0 && (
        <DocAsideSection title={td.fromReceipts(receiptIds.length)}>
          <RefList
            rows={receiptIds.map((id) => {
              const receipt = receipts.get(id);
              return {
                id,
                ref: receipt ? (
                  <span className="font-mono">{receipt.number}</span>
                ) : (
                  <span className="font-mono text-xs">{id}</span>
                ),
                date: receipt && formatDay(receipt.receivedDate),
              };
            })}
          />
        </DocAsideSection>
      )}
      {orders && (
        <DocAsideSection title={tb.fromOrders(orders.length)}>
          <RefList
            rows={orders.map((order) => ({
              id: order.id,
              ref: <span className="font-mono">{order.number}</span>,
              date: formatDay(order.orderDate),
            }))}
          />
        </DocAsideSection>
      )}
    </DocAside>
  );
}
