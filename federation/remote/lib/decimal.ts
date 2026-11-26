/**
 * Money and quantities stay decimal strings: they are reshaped as text, and the totals preview
 * works on scaled integers (`bigint`), never on floats.
 */

/** Trims, drops spaces and reads a decimal comma as a point. */
export const normalizeDecimal = (value: string) => value.replace(/\s/g, "").replace(",", ".");

function parts(value: string) {
  const [whole = "", fraction = ""] = normalizeDecimal(value).split(".");
  return {
    whole: whole.replace(/^0+(?=\d)/, "") || "0",
    fraction: fraction.replace(/0+$/, ""),
  };
}

/** A money amount as the API takes it, with at least two decimals: "1500" is "1500.00". */
export function toApiAmount(value: string) {
  const { whole, fraction } = parts(value);
  return `${whole}.${fraction.padEnd(2, "0")}`;
}

/** A plain decimal without needless zeros: "12.50" is "12.5". */
export function toApiDecimal(value: string) {
  const { whole, fraction } = parts(value);
  return fraction ? `${whole}.${fraction}` : whole;
}

const DECIMAL = /^(-?)(\d*)(?:\.(\d*))?$/;
const pow10 = (n: number) => 10n ** BigInt(n);

/**
 * `value` as an integer count of `10^-scale` units, rounded half up: `toUnits("1.235", 2)` is
 * `124n`. Empty or invalid text counts as zero (a form being typed).
 */
export function toUnits(value: string | null | undefined, scale: number): bigint {
  const match = DECIMAL.exec(normalizeDecimal(value ?? ""));
  if (!match || (!match[2] && !match[3])) return 0n;
  const [, sign, whole, fraction = ""] = match;
  let units = BigInt(`${whole || "0"}${fraction.slice(0, scale).padEnd(scale, "0")}`);
  if ((fraction[scale] ?? "0") >= "5") units += 1n;
  return sign ? -units : units;
}

/** Units of `10^-scale` back to a decimal string with exactly `scale` decimals. */
export function fromUnits(units: bigint, scale: number): string {
  const negative = units < 0n;
  const digits = (negative ? -units : units).toString().padStart(scale + 1, "0");
  const text = scale ? `${digits.slice(0, -scale)}.${digits.slice(-scale)}` : digits;
  return negative ? `-${text}` : text;
}

/** `a / b` rounded half away from zero; `b` is positive. */
function divRound(a: bigint, b: bigint) {
  const half = b / 2n;
  return a >= 0n ? (a + half) / b : -((-a + half) / b);
}

/** A tax rate as a percentage: the spec doesn't say whether 11% is `11` or `0.11`. */
function percentUnits(rate: string) {
  const units = toUnits(rate, 4);
  return units > 0n && units < pow10(4) ? units * 100n : units;
}

export type LineDraft = { quantity: string; unitPrice: string; taxRateId: string };

/** One line's amount before tax, to 2 decimals. */
export function lineAmount(line: Pick<LineDraft, "quantity" | "unitPrice">) {
  // Quantity to 4 decimals times price to 2 decimals is 6 decimals.
  return divRound(toUnits(line.quantity, 4) * toUnits(line.unitPrice, 2), pow10(4));
}

/**
 * Client-side preview of a document's totals, as 2-decimal strings. The API works out the real
 * ones when it saves; each line's tax is rounded on its own, like the line's `line_tax`.
 */
export function previewTotals(
  lines: LineDraft[],
  rateOf: (taxRateId: string) => string | undefined,
) {
  let subtotal = 0n;
  let tax = 0n;
  for (const line of lines) {
    const amount = lineAmount(line);
    subtotal += amount;
    const rate = line.taxRateId ? rateOf(line.taxRateId) : undefined;
    if (rate) tax += divRound(amount * percentUnits(rate), pow10(4) * 100n);
  }
  return {
    subtotal: fromUnits(subtotal, 2),
    tax: fromUnits(tax, 2),
    total: fromUnits(subtotal + tax, 2),
  };
}

/** Whether a decimal string is above zero. */
export const isPositive = (value: string) => toUnits(value, 6) > 0n;

/** `rate` as a percentage string for labels: "0.11" and "11" are both "11". */
export function ratePercent(rate: string) {
  return toApiDecimal(fromUnits(percentUnits(rate), 4));
}
