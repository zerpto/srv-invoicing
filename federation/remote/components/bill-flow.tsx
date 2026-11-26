import {
  BanknotesIcon,
  DocumentTextIcon,
  ReceiptPercentIcon,
  ShoppingCartIcon,
  TruckIcon,
} from "@heroicons/react/24/outline";
import { FlowBar, type FlowStage } from "@zerpto/ui";
import type { ApInvoice } from "@zerpto/sdk";
import { useBillPayments, useBillReceipts, useReceiptOrders } from "../api/bill-chain";
import { useHost } from "../host";
import { useFormatDay, useFormatMoney } from "../lib/format";
import { billChainAccess } from "../permissions";
import { billChainPaths, paths } from "../router";
import { idsOf, sourceStage } from "./source-stage";

/**
 * The bill's chain on the shared flow bar: quotation, purchase order, goods receipt, this bill,
 * payment. The receipt and order steps show the goods receipts in `receiptIds` (the bill's, or
 * those on the new page's lines) and the purchase orders behind them, and the payment step what is
 * allocated to the bill. They link to their pages in the fulfillment, order and payment extensions,
 * each only with that extension's read permission. The orders are known only from the receipts, so
 * without the receipts the order step is unavailable too. Quotation shows disabled with "Soon" (the
 * kit has no badge on a stage, so the word is part of the label). With no `bill` it is the new
 * page's bar: the bill is the pending step.
 */
export function BillFlow({
  bill,
  receiptIds,
}: {
  bill?: Pick<ApInvoice, "id" | "number" | "status" | "vendorId">;
  receiptIds: string[];
}) {
  const { t, permissions } = useHost();
  const tb = t.bill;
  const chain = billChainAccess(permissions);
  const formatDay = useFormatDay();
  const formatMoney = useFormatMoney();
  const ids = idsOf(receiptIds);
  const receipts = useBillReceipts(ids, chain.receipts);
  const orders = useReceiptOrders(receipts.all, chain.orders);
  const orderIds =
    ids.length === 0
      ? []
      : receipts.all && idsOf(receipts.all.flatMap((receipt) => receipt.purchaseOrderIds));
  // Only a posted bill can have payments: nothing is read for a draft, a void or a new one.
  const owed =
    bill?.status === "posted" || bill?.status === "partially_paid" || bill?.status === "paid";
  const payments = useBillPayments(bill?.vendorId ?? "", bill?.id ?? "", chain.payments && owed);
  // The cache may hold payments this user may no longer read.
  const paymentList = !chain.payments ? undefined : owed ? payments.data : [];
  const paymentStage = sourceStage(
    { key: "payment", label: tb.flowPayment, icon: BanknotesIcon },
    paymentList && idsOf(paymentList.map(({ payment }) => payment.id)),
    (id) => {
      const found = paymentList?.find(({ payment }) => payment.id === id);
      return (
        found && {
          id,
          number: found.payment.reference || formatDay(found.payment.paymentDate),
          date: formatDay(found.payment.paymentDate),
          amount: formatMoney(found.amount, found.payment.currency),
          href: billChainPaths.payment(id),
        }
      );
    },
  );

  const soon = (key: string, label: string, icon: FlowStage["icon"]): FlowStage => ({
    key,
    label: t.soon.stage(label),
    icon,
    state: "none",
    unavailable: true,
    documents: [],
  });
  const stages: FlowStage[] = [
    soon("quotation", tb.flowQuotation, DocumentTextIcon),
    sourceStage({ key: "order", label: tb.flowOrder, icon: ShoppingCartIcon }, orderIds, (id) => {
      // The cache may hold an order this user may no longer read.
      const order = chain.orders ? orders.found.get(id) : undefined;
      return (
        order && {
          id,
          number: order.number,
          date: formatDay(order.orderDate),
          amount: formatMoney(order.total, order.currency),
          href: billChainPaths.order(id),
        }
      );
    }),
    sourceStage({ key: "receipt", label: tb.flowReceipt, icon: TruckIcon }, ids, (id) => {
      const receipt = chain.receipts ? receipts.found.get(id) : undefined;
      return (
        receipt && {
          id,
          number: receipt.number,
          date: formatDay(receipt.receivedDate),
          href: billChainPaths.receipt(id),
        }
      );
    }),
    {
      key: "bill",
      label: tb.flowBill,
      icon: ReceiptPercentIcon,
      state: !bill
        ? "none"
        : bill.status === "paid"
          ? "done"
          : bill.status === "partially_paid"
            ? "partial"
            : "open",
      documents: bill
        ? [{ id: bill.id, number: bill.number, href: paths.detail("ap", bill.id) }]
        : [],
      href: bill ? paths.detail("ap", bill.id) : undefined,
    },
    bill?.status === "partially_paid" && paymentStage.state === "done"
      ? { ...paymentStage, state: "partial" }
      : paymentStage,
  ];
  return (
    <FlowBar
      stages={stages}
      current="bill"
      anchor={bill ? "bill" : undefined}
      pending={bill ? undefined : "bill"}
      compact
    />
  );
}
