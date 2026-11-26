/**
 * What the bill screens read from other services: the goods receipts a bill covers or may bill
 * (fulfillment), their purchase orders (order), the payments applied to it (payment) and its items
 * (inventory). All read only, through endpoints those services serve today. A part that is refused
 * or fails is left out of the page, never shown as zero.
 */
import { useQueries, useQuery } from "@tanstack/react-query";
import type { ApPayment, GoodsReceipt, Item, PurchaseOrder } from "@zerpto/sdk";
import { allRows, ITEMS } from "./lookups";
import { queryApi, type ActionError } from "./result";
import { sdk } from "./sdk";

const STALE = 60_000;
/** The API's largest page. */
const PER_PAGE = 100;

const unique = (ids: string[]) => [...new Set(ids)];

/**
 * One GET per id, cached like `useApiQuery`. `found` holds what has loaded; `all` is set only once
 * every id has, in the order asked; `pending` while one is still on its way; `error` the first
 * failure.
 */
export function useRecords<T extends { id: string }>(
  path: string,
  ids: string[],
  get: (id: string, signal: AbortSignal) => Promise<T>,
  enabled: boolean,
) {
  const results = useQueries({
    queries: ids.map((id) => ({
      queryKey: ["get", path, { id }],
      queryFn: ({ signal }: { signal: AbortSignal }) => get(id, signal),
      staleTime: STALE,
      enabled,
    })),
  });
  const found = new Map<string, T>();
  for (const { data } of results) if (data) found.set(data.id, data);
  const all =
    enabled && ids.length > 0 && found.size === ids.length ? [...found.values()] : undefined;
  const pending = enabled && results.some((result) => result.isPending);
  const error = enabled
    ? (results.find((result) => result.isError)?.error as ActionError | undefined)
    : undefined;
  const refetch = () => results.forEach((result) => void result.refetch());
  return { found, all, pending, error, refetch };
}

/** GET /v1/purchasing/receipts/{id}, for each receipt the bill covers. */
export function useBillReceipts(ids: string[], enabled: boolean) {
  return useRecords<GoodsReceipt>(
    "/v1/purchasing/receipts/{id}",
    ids,
    (id, signal) => queryApi(() => sdk.receipts.getGoodsReceipt({ id }, { signal })),
    enabled,
  );
}

/** GET /v1/purchasing/orders/{id}, for each order. */
export function usePurchaseOrders(ids: string[], enabled: boolean) {
  return useRecords<PurchaseOrder>(
    "/v1/purchasing/orders/{id}",
    unique(ids),
    (id, signal) => queryApi(() => sdk.orders.getPurchaseOrder({ id }, { signal })),
    enabled,
  );
}

/** The orders behind those receipts. */
export function useReceiptOrders(receipts: GoodsReceipt[] | undefined, enabled: boolean) {
  return usePurchaseOrders(receipts?.flatMap((receipt) => receipt.purchaseOrderIds) ?? [], enabled);
}

/** GET /v1/catalog/items/{id}, for each item. */
export function useItems(itemIds: string[]) {
  return useRecords<Item>(
    `${ITEMS}/{id}`,
    unique(itemIds),
    (id, signal) => queryApi(() => sdk.items.getItem({ id }, { signal })),
    true,
  );
}

/** The items on a document's lines, by id: their codes and units. */
export function useLineItemCodes(itemIds: string[]) {
  return useItems(itemIds).found;
}

/**
 * GET /v1/purchasing/receipts (posted, this vendor): every page. Which of their lines are billed is
 * worked out from this service's own bills: fulfillment's `billing_status` is not kept yet.
 */
export function useVendorReceipts(vendorId: string, enabled: boolean) {
  return useQuery<GoodsReceipt[], ActionError>({
    queryKey: ["get", "/v1/purchasing/receipts", { vendorId, status: "posted" }],
    queryFn: ({ signal }) =>
      allRows((page) =>
        queryApi(() =>
          sdk.receipts.listGoodsReceipts(
            { vendorId, status: "posted", perPage: PER_PAGE, page },
            { signal },
          ),
        ),
      ),
    staleTime: STALE,
    enabled: enabled && Boolean(vendorId),
  });
}

/** What one posted payment put on this bill. */
export type BillPayment = { payment: ApPayment; amount: string };

/**
 * GET /v1/ap/payments (posted, this vendor): what is allocated to this bill, oldest first. The API
 * has no filter by bill, so every page of the vendor's payments is read.
 */
export function useBillPayments(vendorId: string, billId: string, enabled: boolean) {
  return useQuery<ApPayment[], ActionError, BillPayment[]>({
    queryKey: ["get", "/v1/ap/payments", { vendorId, status: "posted" }],
    queryFn: ({ signal }) =>
      allRows((page) =>
        queryApi(() =>
          sdk.payments.listApPayments(
            { vendorId, status: "posted", perPage: PER_PAGE, page },
            { signal },
          ),
        ),
      ),
    select: (payments) =>
      payments
        .flatMap((payment) =>
          payment.allocations
            .filter((allocation) => allocation.invoiceId === billId)
            .map((allocation) => ({ payment, amount: allocation.amount })),
        )
        .sort((a, b) => a.payment.paymentDate.getTime() - b.payment.paymentDate.getTime()),
    staleTime: STALE,
    enabled,
  });
}
