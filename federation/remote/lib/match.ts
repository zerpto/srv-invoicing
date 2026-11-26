/**
 * The three-way match of a bill line as a preview while it is typed: billed no more than is left
 * of the receipt, at the ordered unit price or within the purchasing tolerance. The API answers the
 * real status when the bill is saved and posted.
 */
import { fromUnits, toApiDecimal, toUnits } from "./decimal";

/** What is known of the receipt line a bill line is for. */
export type ReceiptLineInfo = {
  /** The goods receipt's number. */
  number: string;
  received: string;
  /** What is left to bill: received less what was returned. Falls back to `received`. */
  max?: string;
  /** The order line's unit price; undefined when the order can't be read. */
  orderedPrice?: string;
  /** The purchase order the receipt line belongs to, when it can be read. */
  orderId?: string;
  orderNumber?: string;
};

/** The price tolerance used when the purchasing settings can't be read. */
export const DEFAULT_PRICE_TOLERANCE = "2";

export type LineMatch =
  | { kind: "matched" | "over" | "no_receipt" | "unknown" }
  /** `percent` is signed, to one decimal ("+2.5%"); empty when the ordered price is zero. */
  | { kind: "price" | "within"; percent: string };

export function lineMatch(
  line: { receiptLineId: string; quantity: string; unitPrice: string },
  info: ReceiptLineInfo | undefined,
  tolerance: string = DEFAULT_PRICE_TOLERANCE,
): LineMatch {
  if (!line.receiptLineId) return { kind: "no_receipt" };
  if (!info) return { kind: "unknown" };
  if (toUnits(line.quantity, 4) > toUnits(info.max ?? info.received, 4)) return { kind: "over" };
  if (info.orderedPrice === undefined) return { kind: "unknown" };
  const price = toUnits(line.unitPrice, 4);
  const ordered = toUnits(info.orderedPrice, 4);
  if (price === ordered) return { kind: "matched" };
  if (ordered === 0n) return { kind: "price", percent: "" };
  const tenths = ((price - ordered) * 1000n) / ordered;
  const percent = `${tenths > 0n ? "+" : ""}${toApiDecimal(fromUnits(tenths, 1))}%`;
  const limit = toUnits(tolerance, 1);
  return { kind: (tenths < 0n ? -tenths : tenths) <= limit ? "within" : "price", percent };
}

/** The bill as a whole; `unknown` while a receipt line can't be judged and none fails. */
export function billMatch(
  lines: LineMatch[],
): "not_applicable" | "matched" | "within_tolerance" | "exceeds_tolerance" | "unknown" {
  const compared = lines.filter((line) => line.kind !== "no_receipt");
  if (compared.length === 0) return "not_applicable";
  if (compared.some((line) => line.kind === "over" || line.kind === "price")) {
    return "exceeds_tolerance";
  }
  if (compared.some((line) => line.kind === "unknown")) return "unknown";
  return compared.some((line) => line.kind === "within") ? "within_tolerance" : "matched";
}
