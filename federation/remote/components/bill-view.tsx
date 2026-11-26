import { InformationCircleIcon, PencilSquareIcon } from "@heroicons/react/16/solid";
import { CheckCircleIcon, NoSymbolIcon } from "@heroicons/react/20/solid";
import { BanknotesIcon, ReceiptPercentIcon } from "@heroicons/react/24/outline";
import { Alert, Badge, Button, DocFigure, DocumentPage, TextLink } from "@zerpto/ui";
import type { ApInvoice } from "@zerpto/sdk";
import clsx from "clsx";
import { useState } from "react";
import {
  useBillPayments,
  useBillReceipts,
  useLineItemCodes,
  useReceiptOrders,
} from "../api/bill-chain";
import { useHost } from "../host";
import { fromUnits, toUnits } from "../lib/decimal";
import {
  daysLate,
  isOverdue,
  useFormatDateTime,
  useFormatDay,
  useFormatMoney,
  useRelativeDay,
} from "../lib/format";
import { billChainAccess, invoiceAccess } from "../permissions";
import { billChainPaths, paths } from "../router";
import { BillAbout } from "./bill-about";
import { BillFlow } from "./bill-flow";
import { BillLines } from "./bill-lines";
import { BillPayments } from "./bill-payments";
import { type InvoiceAction, InvoiceActionDialogs } from "./invoice-action-dialogs";
import { PartyProfile } from "./party-profile";
import { SoonCard } from "./soon";
import { StatusBadge } from "./status-badge";

const MATCH_TONES = {
  matched: "success",
  within_tolerance: "brand",
  exceeds_tolerance: "warning",
} as const;

const MATCH_TEXT = {
  matched: "text-accent-700 dark:text-accent-400",
  within_tolerance: "text-brand-700 dark:text-brand-300",
  exceeds_tolerance: "text-danger-700 dark:text-danger-400",
};

/**
 * A vendor bill as a document: header with the vendor, flow and figures; the lines with the note
 * and totals; the payments; the facts beside them. Read only: changes are made on the edit page.
 *
 * Receipts, orders, payments and item codes belong to other services. Without their permission or
 * their answer, the parts that need them are left out and the rest of the page works.
 */
export function BillView({
  id,
  bill,
  refresh,
}: {
  /** The id in the address; actions are sent for it. */
  id: string;
  bill: ApInvoice;
  refresh: () => Promise<void>;
}) {
  const { t, permissions } = useHost();
  const tb = t.bill;
  const td = t.documents;
  const { manage } = invoiceAccess(permissions, "ap");
  const chain = billChainAccess(permissions);
  const formatDay = useFormatDay();
  const formatDateTime = useFormatDateTime();
  const formatMoney = useFormatMoney();
  const relativeDay = useRelativeDay();
  const [action, setAction] = useState<InvoiceAction | null>(null);

  /** Posted and not void: something is paid or due. */
  const owed =
    bill.status === "posted" || bill.status === "partially_paid" || bill.status === "paid";
  const receipts = useBillReceipts(bill.receiptIds ?? [], chain.receipts);
  const orders = useReceiptOrders(receipts.all, chain.orders);
  const payments = useBillPayments(bill.vendorId, bill.id, chain.payments && owed);
  const items = useLineItemCodes(bill.lines.flatMap((line) => (line.itemId ? [line.itemId] : [])));
  // Only what is allowed and read now: a cached list is not shown without its permission.
  const paymentList = chain.payments && owed ? payments.data : undefined;

  const money = (value: string) => formatMoney(value, bill.currency);
  const totalUnits = toUnits(bill.total, 2);
  const paidUnits = totalUnits - toUnits(bill.amountDue, 2);
  // For the bar and the percent only; the amounts shown stay decimal strings.
  const paidShare =
    totalUnits > 0n ? Math.min(1, Number((paidUnits * 10_000n) / totalUnits) / 10_000) : 0;
  const overdue = isOverdue(bill);
  const settled = paidUnits >= totalUnits;
  const dueDate = formatDay(bill.dueDate);
  const match =
    bill.matchStatus && bill.matchStatus !== "not_applicable" ? bill.matchStatus : undefined;

  const pills = (
    <>
      <StatusBadge status={bill.status} />
      {overdue && <Badge tone="warning">{td.overdueBy(daysLate(bill.dueDate))}</Badge>}
      {match && <Badge tone={MATCH_TONES[match]}>{t.match[match]}</Badge>}
    </>
  );

  return (
    <>
      <DocumentPage
        icon={ReceiptPercentIcon}
        kind={tb.kind}
        title={bill.number}
        pills={pills}
        action={
          manage && bill.status === "draft" ? (
            <Button onClick={() => setAction("post")}>
              <CheckCircleIcon aria-hidden="true" className="size-4" />
              {td.post}
            </Button>
          ) : undefined
        }
        tools={
          manage && bill.status === "draft" ? (
            <TextLink href={paths.edit("ap", id)} variant="secondary">
              <PencilSquareIcon aria-hidden="true" className="size-4" />
              {t.common.edit}
            </TextLink>
          ) : chain.recordPayments && owed && bill.status !== "paid" && !settled ? (
            <TextLink href={billChainPaths.recordPayment(bill.id)} variant="secondary">
              <BanknotesIcon aria-hidden="true" className="size-4" />
              {tb.recordPayment}
            </TextLink>
          ) : undefined
        }
        // Void only while no payment is allocated, i.e. while it is `posted`.
        menu={
          manage && bill.status === "posted"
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
        party={<PartyProfile kind="ap" partyId={bill.vendorId} currency={bill.currency} />}
        flow={<BillFlow bill={bill} receiptIds={bill.receiptIds ?? []} />}
        figures={
          <>
            <DocFigure
              label={tb.billTotal}
              value={money(bill.total)}
              note={tb.totalNote(money(bill.subtotal), money(bill.taxTotal))}
            />
            {owed ? (
              <>
                <DocFigure
                  label={tb.paidSoFar}
                  value={money(fromUnits(paidUnits, 2))}
                  note={tb.percentOfTotal(Math.round(paidShare * 100))}
                  bars={[{ label: tb.paid, value: paidShare }]}
                />
                <DocFigure
                  label={td.amountDue}
                  value={money(bill.amountDue)}
                  tone={overdue ? "danger" : undefined}
                  note={
                    settled
                      ? tb.settled
                      : overdue
                        ? tb.overdueSince(dueDate)
                        : tb.dueOn(dueDate, relativeDay(bill.dueDate))
                  }
                />
              </>
            ) : (
              <DocFigure
                label={td.dueDateLabel}
                value={dueDate}
                note={bill.status === "draft" ? relativeDay(bill.dueDate) : undefined}
              />
            )}
            {match && (
              <DocFigure
                label={t.match.label}
                value={<span className={clsx(MATCH_TEXT[match])}>{t.match[match]}</span>}
                note={tb.matchNote}
              />
            )}
          </>
        }
        main={
          <>
            {bill.status === "draft" && (
              <p className="flex items-start gap-1.5 text-sm text-zinc-600 dark:text-zinc-400">
                <InformationCircleIcon
                  aria-hidden="true"
                  className="text-brand-600 dark:text-brand-400 mt-0.5 size-4 shrink-0"
                />
                {t.kinds.ap.draftBannerBody}
              </p>
            )}
            {bill.status === "void" && <Alert tone="info">{td.voidedNote}</Alert>}
            <BillLines
              bill={bill}
              items={items}
              receipts={receipts.all}
              orders={orders.all}
              owed={owed}
            />
            {paymentList && <BillPayments payments={paymentList} />}
            <SoonCard title={t.soon.activity} note={t.soon.activityNote} />
          </>
        }
        aside={<BillAbout bill={bill} receipts={receipts.found} orders={orders.all} />}
        after={
          bill.createdAt && bill.updatedAt ? (
            <p className="text-xs text-zinc-500 dark:text-zinc-400">
              {tb.audit(formatDateTime(bill.createdAt), formatDateTime(bill.updatedAt))}
            </p>
          ) : undefined
        }
      />

      <InvoiceActionDialogs
        kind="ap"
        id={id}
        invoice={bill}
        action={action}
        onClose={() => setAction(null)}
        refresh={refresh}
      />
    </>
  );
}
