/**
 * The SDK clients of these screens. Every request goes through the host's `apiFetch`, which adds
 * and renews the access token; this code never sees it.
 */
import {
  AccountsApi,
  Configuration,
  CustomerInvoiceApi,
  CustomerPaymentApi,
  CustomersApi,
  DeliveriesApi,
  GoodsReceiptApi,
  InvoiceApi,
  OrdersApi,
  PaymentApi,
  ProductItemsApi,
  PurchaseBillApi,
  PurchasingApi,
  SalesApi,
  SalesOrdersApi,
  TaxAndCurrenciesApi,
  TenantsApi,
  VendorsApi,
} from "@zerpto/sdk";
import type { ExtensionApiFetch } from "@zerpto/ui/extension";

let apiFetch: ExtensionApiFetch | undefined;

/** Called by `Routes` with the host's prop before anything is requested. */
export function setApiFetch(next: ExtensionApiFetch) {
  apiFetch = next;
}

/**
 * `fetch` against the API for the few calls the pinned SDK predates (the party balance reports).
 * The host adds the token; the path starts with `/v1/`.
 */
export function rawApiFetch(path: string, init?: RequestInit) {
  if (!apiFetch) throw new TypeError("The host's apiFetch is not set.");
  return apiFetch(path, init);
}

const configuration = new Configuration({
  // The SDK then builds `/v1/...` paths, which is what `apiFetch` takes.
  basePath: "",
  fetchApi: (input, init) => {
    if (!apiFetch) throw new TypeError("The host's apiFetch is not set.");
    return apiFetch(String(input), init);
  },
});

export const sdk = {
  // This service: /v1/ar/invoices and /v1/ap/invoices.
  arInvoices: new CustomerInvoiceApi(configuration),
  apInvoices: new InvoiceApi(configuration),
  // Lookups of the invoice screens, owned by other services. A failed lookup only degrades its
  // field (a plain id input, a name shown as "Unknown"); it never blocks a page or a save.
  customers: new CustomersApi(configuration),
  vendors: new VendorsApi(configuration),
  items: new ProductItemsApi(configuration),
  accounts: new AccountsApi(configuration),
  taxes: new TaxAndCurrenciesApi(configuration),
  tenants: new TenantsApi(configuration),
  // The vendor's invoice file (upload and read) and the purchasing tolerances (order service).
  purchaseBills: new PurchaseBillApi(configuration),
  purchasing: new PurchasingApi(configuration),
  // A customer invoice made from a sales order's deliveries: this service's own endpoint.
  sales: new SalesApi(configuration),
  // The documents' chains (read only), each asked only with that extension's permission.
  salesOrders: new SalesOrdersApi(configuration),
  deliveries: new DeliveriesApi(configuration),
  arPayments: new CustomerPaymentApi(configuration),
  receipts: new GoodsReceiptApi(configuration),
  orders: new OrdersApi(configuration),
  payments: new PaymentApi(configuration),
};
