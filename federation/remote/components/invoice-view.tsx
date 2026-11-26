import { InformationCircleIcon, PencilSquareIcon } from "@heroicons/react/16/solid";
import { CheckCircleIcon, NoSymbolIcon } from "@heroicons/react/20/solid";
import { BanknotesIcon, ReceiptPercentIcon } from "@heroicons/react/24/outline";
import { Alert, Badge, Button, DocFigure, DocumentPage, TextLink } from "@zerpto/ui";
import { useState } from "react";
import { useLineItemCodes } from "../api/bill-chain";
import { isSourced, type SourcedArInvoice } from "../api/line-sources";
import { useInvoicePayments, useOrderDeliveries, useSalesOrders } from "../api/sales-chain";
import { useHost } from "../host";
import { fromUnits, toUnits } from "../lib/decimal";
import {
  daysLate,
  daysUntil,
  isOverdue,
  useFormatDateTime,
  useFormatDay,
  useFormatMoney,
  useRelativeDay,
} from "../lib/format";
import { invoiceAccess, salesChainAccess } from "../permissions";
import { paths, salesChainPaths } from "../router";
import { type InvoiceAction, InvoiceActionDialogs } from "./invoice-action-dialogs";
import { InvoiceAbout } from "./invoice-about";
import { InvoiceLines } from "./invoice-lines";
import { PartyProfile } from "./party-profile";
import { SalesFlow } from "./sales-flow";
import { SoonCard } from "./soon";
import { StatusBadge } from "./status-badge";

/**
 * A customer invoice as a document: header with the customer, flow and figures; the lines with the
 * note and totals; the facts beside them. Read only: changes are made on the edit page.
 *
 * Orders, deliveries, payments and item codes belong to other services. Without their permission or
 * their answer, the parts that need them are left out and the rest of the page works.
 */
export function InvoiceView({
  id,
  invoice,
  refresh,
}: {
  /** The id in the address; actions are sent for it. */
  id: string;
  invoice: SourcedArInvoice;
  refresh: () => Promise<void>;
}) {
  const { t, permissions } = useHost();
  const ts = t.sales;
  const tb = t.bill;
  const td = t.documents;
  const { manage } = invoiceAccess(permissions, "ar");
  const chain = salesChainAccess(permissions);
  const formatDay = useFormatDay();
  const formatDateTime = useFormatDateTime();
  const formatMoney = useFormatMoney();
  const relativeDay = useRelativeDay();
  const [action, setAction] = useState<InvoiceAction | null>(null);

  /** Posted and not void: something is paid or due. */
  const owed =
    invoice.status === "posted" || invoice.status === "partially_paid" || invoice.status === "paid";
  const sourced = invoice.lines.filter(isSourced);
  const orderIds = sourced.flatMap((line) => (line.salesOrderId ? [line.salesOrderId] : []));
  const deliveryIds = [
    ...new Set(sourced.flatMap((line) => (line.deliveryId ? [line.deliveryId] : []))),
  ];
  const orders = useSalesOrders(orderIds, chain.orders);
  const deliveries = useOrderDeliveries(orderIds, chain.deliveries);
  const payments = useInvoicePayments(invoice.customerId, invoice.id, chain.payments && owed);
  const items = useLineItemCodes(
    invoice.lines.flatMap((line) => (line.itemId ? [line.itemId] : [])),
  );
  // Only what is allowed and read now: a cached list is not shown without its permission.
  const paymentList = chain.payments && owed ? payments.data : undefined;
  const found = deliveryIds.flatMap((delivery) => deliveries.found.get(delivery) ?? []);
  const deliveryList =
    deliveryIds.length > 0 && found.length === deliveryIds.length ? found : undefined;

  const money = (value: string) => formatMoney(value, invoice.currency);
  const totalUnits = toUnits(invoice.total, 2);
  const paidUnits = totalUnits - toUnits(invoice.amountDue, 2);
  // For the bar and the percent only; the amounts shown stay decimal strings.
  const paidShare =
    totalUnits > 0n ? Math.min(1, Number((paidUnits * 10_000n) / totalUnits) / 10_000) : 0;
  const overdue = isOverdue(invoice);
  const settled = paidUnits >= totalUnits;
  const dueDate = formatDay(invoice.dueDate);

  return (
    <>
      <DocumentPage
        icon={ReceiptPercentIcon}
        kind={ts.kind}
        title={invoice.number}
        pills={
          <>
            <StatusBadge status={invoice.status} />
            {overdue && <Badge tone="warning">{td.overdueBy(daysLate(invoice.dueDate))}</Badge>}
          </>
        }
        action={
          manage && invoice.status === "draft" ? (
            <Button onClick={() => setAction("post")}>
              <CheckCircleIcon aria-hidden="true" className="size-4" />
              {td.post}
            </Button>
          ) : undefined
        }
        tools={
          manage && invoice.status === "draft" ? (
            <TextLink href={paths.edit("ar", id)} variant="secondary">
              <PencilSquareIcon aria-hidden="true" className="size-4" />
              {t.common.edit}
            </TextLink>
          ) : chain.recordPayments && owed && invoice.status !== "paid" && !settled ? (
            <TextLink href={salesChainPaths.recordPayment(invoice.id)} variant="secondary">
              <BanknotesIcon aria-hidden="true" className="size-4" />
              {ts.recordPayment}
            </TextLink>
          ) : undefined
        }
        // Void only while no payment is allocated, i.e. while it is `posted`.
        menu={
          manage && invoice.status === "posted"
            ? [
                {
                  label: td.void,
                  icon: NoSymbolIcon,
                  tone: "danger",
                  onClick: () => setAction("void"),
                },
              ]
            : undefined
        }
        party={<PartyProfile kind="ar" partyId={invoice.customerId} currency={invoice.currency} />}
        flow={<SalesFlow invoice={invoice} sources={invoice.lines} />}
        figures={
          <>
            <DocFigure
              label={ts.invoiceTotal}
              value={money(invoice.total)}
              note={ts.lineCount(invoice.lines.length)}
            />
            {owed && (
              <>
                <DocFigure
                  label={tb.paidSoFar}
                  value={money(fromUnits(paidUnits, 2))}
                  note={tb.percentOfTotal(Math.round(paidShare * 100))}
                  bars={[{ label: tb.paid, value: paidShare }]}
                />
                <DocFigure
                  label={td.amountDue}
                  value={money(invoice.amountDue)}
                  tone={overdue ? "danger" : undefined}
                  note={settled ? tb.settled : overdue ? td.overdue : undefined}
                />
              </>
            )}
            <DocFigure
              label={td.dueDateLabel}
              value={dueDate}
              tone={overdue ? "danger" : undefined}
              note={
                invoice.status === "void"
                  ? undefined
                  : owed && settled
                    ? tb.settled
                    : overdue
                      ? ts.daysOverdue(daysLate(invoice.dueDate))
                      : daysUntil(invoice.dueDate) >= 0
                        ? ts.daysLeft(daysUntil(invoice.dueDate))
                        : relativeDay(invoice.dueDate)
              }
            />
          </>
        }
        main={
          <>
            {invoice.status === "draft" && (
              <p className="flex items-start gap-1.5 text-sm text-zinc-600 dark:text-zinc-400">
                <InformationCircleIcon
                  aria-hidden="true"
                  className="text-brand-600 dark:text-brand-400 mt-0.5 size-4 shrink-0"
                />
                {t.kinds.ar.draftBannerBody}
              </p>
            )}
            {invoice.status === "void" && <Alert tone="info">{td.voidedNote}</Alert>}
            <InvoiceLines
              invoice={invoice}
              items={items}
              orders={orders.found}
              deliveries={deliveries.found}
              owed={owed}
            />
            <SoonCard title={t.soon.activity} note={t.soon.activityNote} />
          </>
        }
        aside={
          <InvoiceAbout
            invoice={invoice}
            orders={orders.all}
            deliveries={deliveryList}
            payments={paymentList}
          />
        }
        after={
          invoice.createdAt && invoice.updatedAt ? (
            <p className="text-xs text-zinc-500 dark:text-zinc-400">
              {tb.audit(formatDateTime(invoice.createdAt), formatDateTime(invoice.updatedAt))}
            </p>
          ) : undefined
        }
      />

      <InvoiceActionDialogs
        kind="ar"
        id={id}
        invoice={invoice}
        action={action}
        onClose={() => setAction(null)}
        refresh={refresh}
      />
    </>
  );
}
