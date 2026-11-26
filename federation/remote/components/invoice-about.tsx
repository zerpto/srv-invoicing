import { DocAside, DocAsideSection, FactRows } from "@zerpto/ui";
import type { Delivery, SalesOrder } from "@zerpto/sdk";
import type { SourcedArInvoice } from "../api/line-sources";
import type { InvoicePayment } from "../api/sales-chain";
import { useHost } from "../host";
import { useFormatDay } from "../lib/format";

/** Links one under the other, right-aligned in a fact row. */
function Links({ links }: { links: { id: string; label: string }[] }) {
  return (
    <span className="flex flex-col items-end">
      {links.map((link) => (
        <span key={link.id} className="font-mono">
          {link.label}
        </span>
      ))}
    </span>
  );
}

/** Reference facts: dates, the journal entry, and the documents around the invoice. */
export function InvoiceAbout({
  invoice,
  orders,
  deliveries,
  payments,
}: {
  invoice: SourcedArInvoice;
  orders: SalesOrder[] | undefined;
  deliveries: Delivery[] | undefined;
  payments: InvoicePayment[] | undefined;
}) {
  const { t } = useHost();
  const ts = t.sales;
  const td = t.documents;
  const formatDay = useFormatDay();

  const related: [string, React.ReactNode][] = [];
  if (orders?.length) {
    related.push([
      ts.flowOrder,
      <Links
        key="order"
        links={orders.map((o) => ({
          id: o.id,
          label: o.number,
        }))}
      />,
    ]);
  }
  if (deliveries?.length) {
    related.push([
      ts.flowDelivery,
      <Links
        key="delivery"
        links={deliveries.map((d) => ({
          id: d.id,
          label: d.number,
        }))}
      />,
    ]);
  }
  if (payments?.length) {
    related.push([
      ts.flowPayment,
      <Links
        key="payment"
        links={payments.map(({ payment }) => ({
          id: payment.id,
          label: payment.reference || formatDay(payment.paymentDate),
        }))}
      />,
    ]);
  }

  return (
    <DocAside title={ts.about}>
      <DocAsideSection title={t.bill.dates}>
        <FactRows
          rows={[
            [td.invoiceDate, formatDay(invoice.invoiceDate)],
            [td.dueDateLabel, formatDay(invoice.dueDate)],
          ]}
        />
      </DocAsideSection>
      <DocAsideSection title={t.bill.accounting}>
        <FactRows rows={[[td.currency, invoice.currency]]} />
        {invoice.journalEntryId && (
          <div className="mt-1.5 text-sm">
            <p className="text-zinc-500 dark:text-zinc-400">{td.journalEntry}</p>
            <p className="font-mono text-xs break-all text-zinc-900 dark:text-white">
              {invoice.journalEntryId}
            </p>
          </div>
        )}
      </DocAsideSection>
      {related.length > 0 && (
        <DocAsideSection title={ts.related}>
          <FactRows rows={related} />
        </DocAsideSection>
      )}
    </DocAside>
  );
}
