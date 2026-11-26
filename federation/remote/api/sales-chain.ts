/**
 * What the customer invoice screens read from other services: sales orders (order), their
 * deliveries (fulfillment) and the customer's payments (payment). All read only, through endpoints
 * those services serve today. A part that is refused or fails is left out, never shown as zero.
 */
import { useQueries, useQuery } from "@tanstack/react-query";
import type { ArPayment, Delivery, SalesOrder } from "@zerpto/sdk";
import { useRecords } from "./bill-chain";
import { allRows } from "./lookups";
import { queryApi, type ActionError } from "./result";
import { sdk } from "./sdk";

const STALE = 60_000;
const PER_PAGE = 100;

/** GET /v1/sales/orders/{id}, for each order. */
export function useSalesOrders(ids: string[], enabled: boolean) {
  return useRecords<SalesOrder>(
    "/v1/sales/orders/{id}",
    [...new Set(ids)],
    (id, signal) => queryApi(() => sdk.salesOrders.getSalesOrder({ id }, { signal })),
    enabled,
  );
}

/** GET /v1/sales/orders (this customer): every page, newest first. */
export function useCustomerOrders(customerId: string, enabled: boolean) {
  return useQuery<SalesOrder[], ActionError>({
    queryKey: ["get", "/v1/sales/orders", { customerId }],
    queryFn: ({ signal }) =>
      allRows((page) =>
        queryApi(() =>
          sdk.salesOrders.listSalesOrders({ customerId, perPage: PER_PAGE, page }, { signal }),
        ),
      ),
    staleTime: STALE,
    enabled: enabled && Boolean(customerId),
  });
}

/**
 * GET /v1/sales/deliveries?sales_order_id= for each order (there is no read by id). `found` holds
 * the deliveries by id.
 */
export function useOrderDeliveries(orderIds: string[], enabled: boolean) {
  const results = useQueries({
    queries: [...new Set(orderIds)].map((salesOrderId) => ({
      queryKey: ["get", "/v1/sales/deliveries", { salesOrderId }],
      queryFn: ({ signal }: { signal: AbortSignal }) =>
        allRows<Delivery>((page) =>
          queryApi(() =>
            sdk.deliveries.listDeliveries({ salesOrderId, perPage: PER_PAGE, page }, { signal }),
          ),
        ),
      staleTime: STALE,
      enabled,
    })),
  });
  const found = new Map<string, Delivery>();
  if (enabled) {
    for (const { data } of results)
      for (const delivery of data ?? []) found.set(delivery.id, delivery);
  }
  const loaded = enabled && results.length > 0 && results.every((result) => result.data);
  const error = enabled
    ? (results.find((result) => result.isError)?.error as ActionError | undefined)
    : undefined;
  const refetch = () => results.forEach((result) => void result.refetch());
  const pending = enabled && results.some((result) => result.isPending);
  return { found, loaded, pending, error, refetch };
}

/** What one posted customer payment put on this invoice. */
export type InvoicePayment = { payment: ArPayment; amount: string };

/**
 * GET /v1/ar/payments (this customer; only posted ones are listed): what is allocated to this
 * invoice, oldest first. The API has no filter by invoice, so every page is read.
 */
export function useInvoicePayments(customerId: string, invoiceId: string, enabled: boolean) {
  return useQuery<ArPayment[], ActionError, InvoicePayment[]>({
    queryKey: ["get", "/v1/ar/payments", { customerId }],
    queryFn: ({ signal }) =>
      allRows((page) =>
        queryApi(() =>
          sdk.arPayments.listArPayments({ customerId, perPage: PER_PAGE, page }, { signal }),
        ),
      ),
    select: (payments) =>
      payments
        .flatMap((payment) =>
          payment.allocations
            .filter((allocation) => allocation.invoiceId === invoiceId)
            .map((allocation) => ({ payment, amount: allocation.amount })),
        )
        .sort((a, b) => a.payment.paymentDate.getTime() - b.payment.paymentDate.getTime()),
    staleTime: STALE,
    enabled,
  });
}

/**
 * A posted delivery by id, for `?delivery=`: the fulfillment API has no read by id, so the posted
 * deliveries are listed (every page) and the id looked for. Idle without an id.
 */
export function useLinkedDelivery(id: string, enabled: boolean) {
  return useQuery<Delivery | null, ActionError>({
    queryKey: ["get", "/v1/sales/deliveries", { status: "posted", find: id }],
    queryFn: async ({ signal }) => {
      const rows = await allRows<Delivery>((page) =>
        queryApi(() =>
          sdk.deliveries.listDeliveries({ status: "posted", perPage: PER_PAGE, page }, { signal }),
        ),
      );
      return rows.find((delivery) => delivery.id === id) ?? null;
    },
    staleTime: STALE,
    enabled: enabled && Boolean(id),
  });
}
