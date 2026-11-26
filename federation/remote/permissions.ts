import type { DocKind } from "./api/invoices";
import { EXTENSION_KEY } from "./extension";

/**
 * The permissions these screens expect `manifest.yaml` to declare, ported from the monolith's
 * `ar.read`/`ar.manage` and `ap.read`/`ap.manage`. Keep in step with the manifest.
 */
export const permissionKeys = ["ar.read", "ar.manage", "ap.read", "ap.manage"].map(
  (permission) => `zerpto.${EXTENSION_KEY}.${permission}`,
);

/**
 * What the user may do with customer invoices (`ar`) or vendor bills (`ap`), from the
 * `permissions` the host passes. For showing and hiding controls only; the API enforces access.
 * `.manage` (create, edit, post, void) also reads.
 */
export function invoiceAccess(permissions: readonly string[], kind: DocKind) {
  const manage = permissions.includes(`zerpto.${EXTENSION_KEY}.${kind}.manage`);
  return {
    manage,
    read: manage || permissions.includes(`zerpto.${EXTENSION_KEY}.${kind}.read`),
  };
}

/**
 * What of a bill's chain the user may read. The records belong to other extensions (fulfillment,
 * order, payment); a company without one has no such keys. The bill page asks for them only with
 * these. `recordPayments`: may also record a vendor payment.
 */
export function billChainAccess(permissions: readonly string[]) {
  const reads = (extension: string, resource: string) =>
    permissions.includes(`zerpto.${extension}.${resource}.read`) ||
    permissions.includes(`zerpto.${extension}.${resource}.manage`);
  return {
    receipts: reads("fulfillment", "purchasing"),
    orders: reads("order", "purchasing"),
    payments: reads("payment", "ap"),
    recordPayments: permissions.includes("zerpto.payment.ap.manage"),
  };
}

/**
 * What of a customer invoice's chain the user may read: sales orders (order), deliveries
 * (fulfillment) and customer payments (payment). `recordPayments`: may also record one.
 */
export function salesChainAccess(permissions: readonly string[]) {
  const reads = (extension: string, resource: string) =>
    permissions.includes(`zerpto.${extension}.${resource}.read`) ||
    permissions.includes(`zerpto.${extension}.${resource}.manage`);
  return {
    orders: reads("order", "sales"),
    deliveries: reads("fulfillment", "sales"),
    payments: reads("payment", "ar"),
    recordPayments: permissions.includes("zerpto.payment.ar.manage"),
  };
}
