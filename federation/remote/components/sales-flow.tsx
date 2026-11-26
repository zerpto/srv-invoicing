import {
  BanknotesIcon,
  ClipboardDocumentListIcon,
  DocumentTextIcon,
  ReceiptPercentIcon,
  TruckIcon,
} from "@heroicons/react/24/outline";
import { FlowBar, type FlowStage } from "@zerpto/ui";
import type { ArInvoice } from "@zerpto/sdk";
import type { LineSource } from "../api/line-sources";
import { useInvoicePayments, useOrderDeliveries, useSalesOrders } from "../api/sales-chain";
import { useHost } from "../host";
import { useFormatDay, useFormatMoney } from "../lib/format";
import { salesChainAccess } from "../permissions";
import { paths, salesChainPaths } from "../router";
import { idsOf, sourceStage } from "./source-stage";

/** The order and delivery a line comes from; a line typed by hand has neither. */
type Source = Partial<Pick<LineSource, "salesOrderId" | "deliveryId">>;

/**
 * The sales chain on the shared flow bar: quotation, sales order, delivery, this invoice, payment.
 * The order and delivery steps show what `sources` (the invoice's lines, or the delivery chosen on
 * the new page) name, and the payment step what is allocated to the invoice. They link to their
 * pages in the order, fulfillment and payment extensions, each only with that extension's read
 * permission. Quotation shows disabled with "Soon". With no `invoice` it is the new page's bar: the
 * invoice is the pending step.
 */
export function SalesFlow({
  invoice,
  sources,
}: {
  invoice?: Pick<ArInvoice, "id" | "number" | "status" | "customerId">;
  sources: Source[];
}) {
  const { t, permissions } = useHost();
  const ts = t.sales;
  const chain = salesChainAccess(permissions);
  const formatDay = useFormatDay();
  const formatMoney = useFormatMoney();
  const orderIds = idsOf(sources.map((source) => source.salesOrderId));
  const deliveryIds = idsOf(sources.map((source) => source.deliveryId));
  const orders = useSalesOrders(orderIds, chain.orders);
  // Deliveries are read through their orders: the fulfillment API has no read of one delivery.
  const deliveries = useOrderDeliveries(orderIds, chain.deliveries);
  // Only a posted invoice can have payments: nothing is read for a draft, a void or a new one.
  const owed =
    invoice?.status === "posted" ||
    invoice?.status === "partially_paid" ||
    invoice?.status === "paid";
  const payments = useInvoicePayments(
    invoice?.customerId ?? "",
    invoice?.id ?? "",
    chain.payments && owed,
  );
  // The cache may hold payments this user may no longer read.
  const paymentList = !chain.payments ? undefined : owed ? payments.data : [];
  const paymentStage = sourceStage(
    { key: "payment", label: ts.flowPayment, icon: BanknotesIcon },
    paymentList && idsOf(paymentList.map(({ payment }) => payment.id)),
    (id) => {
      const found = paymentList?.find(({ payment }) => payment.id === id);
      return (
        found && {
          id,
          number: found.payment.reference || formatDay(found.payment.paymentDate),
          date: formatDay(found.payment.paymentDate),
          amount: formatMoney(found.amount, found.payment.currency),
          href: salesChainPaths.payment(id),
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
    soon("quotation", ts.flowQuotation, DocumentTextIcon),
    sourceStage(
      { key: "order", label: ts.flowOrder, icon: ClipboardDocumentListIcon },
      orderIds,
      (id) => {
        // The cache may hold an order this user may no longer read.
        const order = chain.orders ? orders.found.get(id) : undefined;
        return (
          order && {
            id,
            number: order.number,
            date: formatDay(order.orderDate),
            amount: formatMoney(order.total, order.currency),
            href: salesChainPaths.order(id),
          }
        );
      },
    ),
    sourceStage({ key: "delivery", label: ts.flowDelivery, icon: TruckIcon }, deliveryIds, (id) => {
      const delivery = deliveries.found.get(id);
      return (
        delivery && {
          id,
          number: delivery.number,
          date: formatDay(delivery.deliveryDate),
          href: salesChainPaths.delivery(id),
        }
      );
    }),
    {
      key: "invoice",
      label: ts.flowInvoice,
      icon: ReceiptPercentIcon,
      state: !invoice
        ? "none"
        : invoice.status === "paid"
          ? "done"
          : invoice.status === "partially_paid"
            ? "partial"
            : "open",
      documents: invoice
        ? [{ id: invoice.id, number: invoice.number, href: paths.detail("ar", invoice.id) }]
        : [],
      href: invoice ? paths.detail("ar", invoice.id) : undefined,
    },
    invoice?.status === "partially_paid" && paymentStage.state === "done"
      ? { ...paymentStage, state: "partial" }
      : paymentStage,
  ];
  return (
    <FlowBar
      stages={stages}
      current="invoice"
      anchor={invoice ? "invoice" : undefined}
      pending={invoice ? undefined : "invoice"}
      compact
    />
  );
}
