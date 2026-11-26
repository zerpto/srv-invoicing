/**
 * What the invoice screens look up to fill pickers and show names: customers and vendors (partner
 * service), items (inventory), accounts (accounting), tax rates and currencies, and the tenant
 * (IAM). They belong to other services, which may be missing or refuse the user: a failed lookup
 * only degrades its field and never blocks a page or a save.
 */
import { useQuery } from "@tanstack/react-query";
import type { Account, BusinessPartner, Currency, Item, TaxRate } from "@zerpto/sdk";
import { useMemo } from "react";
import type { DocKind } from "./invoices";
import { useApiQuery } from "./query";
import { queryApi, type ActionError } from "./result";
import { sdk } from "./sdk";

/** The API's largest page. */
const PER_PAGE = 100;
/** Rows a picker shows per search. */
const SEARCH_PAGE = 20;
const LOOKUP_STALE = 5 * 60_000;

export const CUSTOMERS = "/v1/partner/customers";
export const VENDORS = "/v1/partner/vendors";
export const ITEMS = "/v1/catalog/items";

type Page<T> = { data: T[]; pagination?: { totalPages: number } };

/** Every page of a short list. */
export async function allRows<T>(fetchPage: (page: number) => Promise<Page<T>>) {
  const rows: T[] = [];
  for (let page = 1, pages = 1; page <= pages; page += 1) {
    const result = await fetchPage(page);
    rows.push(...result.data);
    pages = result.pagination?.totalPages ?? 1;
  }
  return rows;
}

function useLookup<T extends { id: string }>(
  path: string,
  fetchPage: (page: number, signal: AbortSignal) => Promise<Page<T>>,
) {
  const query = useQuery<T[], ActionError>({
    queryKey: ["get", path, "all"],
    queryFn: ({ signal }) => allRows((page) => fetchPage(page, signal)),
    staleTime: LOOKUP_STALE,
  });
  const rows = useMemo(() => query.data ?? [], [query.data]);
  const byId = useMemo(() => new Map(rows.map((row) => [row.id, row])), [rows]);
  return {
    rows,
    byId,
    /** The list arrived. */
    ready: query.data !== undefined,
    /** It can't be had: refused or failed. */
    unavailable: query.isError && query.data === undefined,
  };
}

/** GET /v1/accounting/accounts, the whole chart of accounts. */
export function useAccountLookup() {
  return useLookup<Account>("/v1/accounting/accounts", (page, signal) =>
    queryApi(() => sdk.accounts.listAccounts({ perPage: PER_PAGE, page }, { signal })),
  );
}

/** GET /v1/tax-rates, all of them (archived ones too, to name the rate of an old line). */
export function useTaxRateLookup() {
  return useLookup<TaxRate>("/v1/tax-rates", (page, signal) =>
    queryApi(() => sdk.taxes.listTaxRates({ perPage: PER_PAGE, page }, { signal })),
  );
}

/** GET /v1/ref/currencies */
export function useCurrencies() {
  const query = useQuery<Currency[], ActionError>({
    queryKey: ["get", "/v1/ref/currencies"],
    queryFn: async ({ signal }) =>
      (await queryApi(() => sdk.taxes.listCurrencies({ signal }))).data,
    staleTime: LOOKUP_STALE,
  });
  return query.data ?? [];
}

/** The tenant's base currency (GET /v1/iam/tenant), new documents default to it. */
export function useBaseCurrency() {
  const query = useApiQuery("/v1/iam/tenant", {}, () => sdk.tenants.getTenant(), {
    staleTime: LOOKUP_STALE,
  });
  return {
    currency: query.data?.baseCurrency,
    /** Settled either way: loaded, or failed (then the form falls back). */
    settled: !query.isPending,
  };
}

/** GET /v1/partner/customers or /vendors: the active parties matching `q`, one short page. */
export function usePartySearch(kind: DocKind, q: string) {
  return useQuery<BusinessPartner[], ActionError>({
    queryKey: [
      "get",
      kind === "ar" ? CUSTOMERS : VENDORS,
      { q, status: "active", perPage: SEARCH_PAGE },
    ],
    queryFn: async ({ signal }) => {
      const request = { status: "active" as const, perPage: SEARCH_PAGE, ...(q && { q }) };
      const page =
        kind === "ar"
          ? await queryApi(() => sdk.customers.listCustomers(request, { signal }))
          : await queryApi(() => sdk.vendors.listVendors(request, { signal }));
      return page.data;
    },
    staleTime: 30_000,
  });
}

/** GET /v1/partner/customers/{id} or /vendors/{id}, cached so lists don't refetch per row. */
export function useParty(kind: DocKind, id: string | undefined) {
  return useApiQuery(
    `${kind === "ar" ? CUSTOMERS : VENDORS}/{id}`,
    { id: id ?? "" },
    async (request): Promise<{ data: BusinessPartner; meta: object }> =>
      kind === "ar"
        ? await sdk.customers.getCustomer(request)
        : await sdk.vendors.getVendor(request),
    { enabled: Boolean(id), staleTime: LOOKUP_STALE },
  );
}

/** GET /v1/catalog/items: the active items matching `q`, one short page. */
export function useItemSearch(q: string) {
  return useQuery<Item[], ActionError>({
    queryKey: ["get", ITEMS, { q, status: "active", perPage: SEARCH_PAGE }],
    queryFn: async ({ signal }) =>
      (
        await queryApi(() =>
          sdk.items.listItems(
            { status: "active", perPage: SEARCH_PAGE, ...(q && { q }) },
            { signal },
          ),
        )
      ).data,
    staleTime: 30_000,
  });
}

/** GET /v1/catalog/items/{id}; idle without an id. */
export function useItem(id: string | undefined) {
  return useApiQuery(`${ITEMS}/{id}`, { id: id ?? "" }, (request) => sdk.items.getItem(request), {
    enabled: Boolean(id),
    staleTime: LOOKUP_STALE,
  });
}

/** Pages read for a picker: a long list is cut at this many parties (searched client side). */
const PICKER_PAGES = 5;

/**
 * GET /v1/partner/customers or /vendors: the active parties for a rich picker, the first
 * `PICKER_PAGES` pages. `truncated` says there are more than were read.
 */
export function usePartyOptions(kind: DocKind) {
  const query = useQuery<{ rows: BusinessPartner[]; truncated: boolean }, ActionError>({
    queryKey: ["get", kind === "ar" ? CUSTOMERS : VENDORS, { status: "active", picker: true }],
    queryFn: async ({ signal }) => {
      const rows: BusinessPartner[] = [];
      let truncated = false;
      for (let page = 1; page <= PICKER_PAGES; page += 1) {
        const request = { status: "active" as const, perPage: PER_PAGE, page };
        const result =
          kind === "ar"
            ? await queryApi(() => sdk.customers.listCustomers(request, { signal }))
            : await queryApi(() => sdk.vendors.listVendors(request, { signal }));
        rows.push(...result.data);
        const pages = result.pagination?.totalPages ?? 1;
        if (page >= pages) break;
        if (page === PICKER_PAGES) truncated = true;
      }
      return { rows, truncated };
    },
    staleTime: LOOKUP_STALE,
  });
  return query;
}

/** The purchasing tolerances (order service); the bill form's price check uses the price one. */
export function usePurchasingSettings(enabled: boolean) {
  return useQuery({
    queryKey: ["get", "/v1/purchasing/settings"],
    queryFn: async ({ signal }) =>
      (await queryApi(() => sdk.purchasing.getPurchasingSettings({ signal }))) as {
        priceTolerancePercent: string;
        quantityTolerancePercent: string;
      },
    enabled,
    staleTime: LOOKUP_STALE,
    retry: false,
  });
}
