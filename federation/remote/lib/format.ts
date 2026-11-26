import type { Account, Address, TaxRate } from "@zerpto/sdk";
import { useCallback } from "react";
import type { AnyInvoice } from "../api/invoices";
import { useHost } from "../host";
import { isPositive, ratePercent, toApiDecimal } from "./decimal";

/** `Intl` formats a decimal string exactly; TypeScript's types only know numbers. */
const exact = (value: string) => value as unknown as number;

/** API money for display, e.g. "Rp 1.500.000". Whole amounts drop the decimals. */
export function useFormatMoney() {
  const { locale } = useHost();
  return useCallback(
    (amount: string, currency: string) => {
      try {
        return new Intl.NumberFormat(locale, {
          style: "currency",
          currency,
          minimumFractionDigits: toApiDecimal(amount).includes(".") ? 2 : 0,
          maximumFractionDigits: 2,
        }).format(exact(amount));
      } catch {
        // A currency code `Intl` doesn't know (one being typed).
        return `${currency} ${amount}`;
      }
    },
    [locale],
  );
}

/** A quantity in the user's number format. */
export function useFormatQuantity() {
  const { locale } = useHost();
  return useCallback(
    (value: string) =>
      new Intl.NumberFormat(locale, { maximumFractionDigits: 6 }).format(exact(value)),
    [locale],
  );
}

/** A date-only value: the SDK's `Date` is the local midnight of the stated day, so no day shift. */
export function useFormatDay() {
  const { locale } = useHost();
  return useCallback(
    (date: Date) => new Intl.DateTimeFormat(locale, { dateStyle: "medium" }).format(date),
    [locale],
  );
}

/** A timestamp, in the browser's timezone. */
export function useFormatDateTime() {
  const { locale } = useHost();
  return useCallback(
    (date: Date) =>
      new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short" }).format(date),
    [locale],
  );
}

/** A date as a `YYYY-MM-DD` string in local time: for date inputs and comparisons. */
export function toDateInput(date: Date) {
  const offset = date.getTimezoneOffset() * 60_000;
  return new Date(date.getTime() - offset).toISOString().slice(0, 10);
}

/** Today as `YYYY-MM-DD` in the browser's timezone. */
export function today() {
  return toDateInput(new Date());
}

/** Posted and not fully paid, past its due date. */
export function isOverdue(invoice: Pick<AnyInvoice, "status" | "dueDate" | "amountDue">) {
  return (
    (invoice.status === "posted" || invoice.status === "partially_paid") &&
    toDateInput(invoice.dueDate) < today() &&
    isPositive(invoice.amountDue)
  );
}

/** Whole days between the due date and today. */
export function daysLate(dueDate: Date) {
  const due = Date.parse(toDateInput(dueDate));
  return Math.max(1, Math.round((Date.parse(today()) - due) / 86_400_000));
}

/** Whole days from today to `date` (negative when past). */
export function daysUntil(date: Date) {
  return Math.round((Date.parse(toDateInput(date)) - Date.parse(today())) / 86_400_000);
}

/** `date` (`YYYY-MM-DD`) plus `days`, or "" for no date. */
export function addDays(date: string, days: number) {
  const next = new Date(`${date}T00:00:00Z`);
  if (Number.isNaN(next.getTime())) return "";
  next.setUTCDate(next.getUTCDate() + days);
  return next.toISOString().slice(0, 10);
}

/** How far a date is from today, in words: "in 3 days", "yesterday". */
export function useRelativeDay() {
  const { locale } = useHost();
  return useCallback(
    (date: Date) => {
      return new Intl.RelativeTimeFormat(locale, { numeric: "auto" }).format(
        daysUntil(date),
        "day",
      );
    },
    [locale],
  );
}

/** A partner's address on one line, leaving out the parts it does not have. */
export function addressText(address: Address | null | undefined) {
  if (!address) return "";
  const { line1, line2, village, subDistrict, district, province, postalCode, country } = address;
  return [line1, line2, village, subDistrict, district, province, postalCode, country]
    .map((part) => part?.trim())
    .filter(Boolean)
    .join(", ");
}

export function accountLabel(account: Pick<Account, "code" | "name">) {
  return `${account.code} · ${account.name}`;
}

/** "PPN 11%" stays as is; a name without the rate gets it appended: "Service tax (5%)". */
export function taxLabel({ name, rate }: Pick<TaxRate, "name" | "rate">) {
  const percent = ratePercent(rate);
  return name.includes(`${percent}%`) ? name : `${name} (${percent}%)`;
}

/** Combobox options from accounts: active, postable and of one of `types`. */
export function accountOptions(accounts: Account[], types: Account["type"][]) {
  return accounts
    .filter(
      (account) =>
        account.status === "active" && account.isPostable && types.includes(account.type),
    )
    .sort((a, b) => a.code.localeCompare(b.code, undefined, { numeric: true }))
    .map((account) => ({
      value: account.id,
      label: accountLabel(account),
      description: account.description ?? undefined,
    }));
}
