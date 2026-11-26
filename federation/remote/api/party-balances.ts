/**
 * What each customer owes you or you owe each vendor, for the rich pickers: one call to this
 * service's own `GET /v1/reports/customer-summaries` or `vendor-summaries` for the ids offered.
 * The pinned SDK predates them, so the call goes through the host's `apiFetch` directly. A refused
 * or failed call only leaves the figures out of the picker.
 */
import { useQuery } from "@tanstack/react-query";
import type { DocKind } from "./invoices";
import { rawApiFetch } from "./sdk";

export type PartyBalance = {
  /** Unpaid and overdue amounts, decimal strings in the base currency. */
  unpaid: string;
  overdue: string;
};

type Row = { party_id?: unknown; unpaid_amount?: unknown; overdue_amount?: unknown };

/** The API takes at most 100 ids a call. */
const MAX_IDS = 100;

/** Balances by party id for up to 100 ids; idle while `enabled` is false or there are no ids. */
export function usePartyBalances(kind: DocKind, ids: string[], enabled = true) {
  const asked = ids.slice(0, MAX_IDS);
  return useQuery<Map<string, PartyBalance>>({
    queryKey: ["get", `/v1/reports/${kind === "ar" ? "customer" : "vendor"}-summaries`, asked],
    queryFn: async ({ signal }) => {
      const param = kind === "ar" ? "customer_ids" : "vendor_ids";
      const path = kind === "ar" ? "customer-summaries" : "vendor-summaries";
      const response = await rawApiFetch(
        `/v1/reports/${path}?${param}=${asked.map(encodeURIComponent).join(",")}`,
        { signal },
      );
      if (!response.ok) throw new Error(`summaries ${response.status}`);
      const body = (await response.json()) as { data?: { rows?: Row[] } };
      const map = new Map<string, PartyBalance>();
      for (const row of body.data?.rows ?? []) {
        if (typeof row.party_id !== "string") continue;
        map.set(row.party_id, {
          unpaid: typeof row.unpaid_amount === "string" ? row.unpaid_amount : "0",
          overdue: typeof row.overdue_amount === "string" ? row.overdue_amount : "0",
        });
      }
      return map;
    },
    enabled: enabled && asked.length > 0,
    staleTime: 60_000,
    retry: false,
  });
}
