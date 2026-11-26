import type { Item } from "@zerpto/sdk";
import {
  Badge,
  ComboboxField,
  type EditableColumn,
  EditableTable,
  MoneyField,
  SelectField,
  TableTotals,
  TextField,
} from "@zerpto/ui";
import { useMemo } from "react";
import { Controller, useFieldArray, useFormContext, useWatch } from "react-hook-form";
import type { DocKind } from "../api/invoices";
import { isSourced } from "../api/line-sources";
import { useAccountLookup, useTaxRateLookup } from "../api/lookups";
import { useHost } from "../host";
import { fromUnits, lineAmount, previewTotals } from "../lib/decimal";
import {
  accountLabel,
  accountOptions,
  taxLabel,
  useFormatMoney,
  useFormatQuantity,
} from "../lib/format";
import { blankLine, type InvoiceValues } from "../lib/invoice-form-values";
import { DEFAULT_PRICE_TOLERANCE, lineMatch, type ReceiptLineInfo } from "../lib/match";
import { ItemField } from "./item-field";

/** `options`, plus the chosen id when the list doesn't have it (archived, or not loaded). */
function withChosen(options: { value: string; label: string }[], chosen: string, label: string) {
  if (!chosen || options.some((option) => option.value === chosen)) return options;
  return [...options, { value: chosen, label }];
}

/** What is known of the delivery line an invoice line is for. */
export type DeliveryLineInfo = { number: string; delivered: string };

const muted = "block px-3 whitespace-nowrap text-zinc-500 dark:text-zinc-400";
const dash = <span className="block px-3 text-zinc-400">—</span>;

/**
 * The lines of an invoice or a bill as a table, with live totals. Renders inside the form's
 * `FormProvider`, in a card without padding.
 *
 * A line made from a delivery or a goods receipt keeps its item. Its source columns show only on
 * documents that have such lines.
 */
export function LineItemsEditor({
  kind,
  receiptLines,
  deliveryLines,
  allowEmpty = false,
  tolerance = DEFAULT_PRICE_TOLERANCE,
}: {
  kind: DocKind;
  /** The price tolerance in percent (the purchasing settings'), for the match chips. */
  tolerance?: string;
  /** By receipt line id, for the receipts that could be read. Set when receipts are in play. */
  receiptLines?: Map<string, ReceiptLineInfo>;
  /** By delivery line id, for the deliveries that could be read. */
  deliveryLines?: Map<string, DeliveryLineInfo>;
  /** Whether the last line may be removed (lines can be added from receipts). */
  allowEmpty?: boolean;
}) {
  const { t } = useHost();
  const td = t.documents;
  const tf = t.form;
  const formatMoney = useFormatMoney();
  const formatQuantity = useFormatQuantity();
  const {
    register,
    control,
    setValue,
    getValues,
    formState: { errors },
  } = useFormContext<InvoiceValues>();
  const { fields, append, remove } = useFieldArray({ control, name: "lines" });
  const lines = useWatch({ control, name: "lines" });
  const currency = useWatch({ control, name: "currency" });
  const accounts = useAccountLookup();
  const taxRates = useTaxRateLookup();

  const totals = useMemo(
    () => previewTotals(lines ?? [], (id) => taxRates.byId.get(id)?.rate),
    [lines, taxRates.byId],
  );
  const taxOptions = useMemo(
    () => [
      { value: "", label: td.noTax },
      ...taxRates.rows
        .filter((rate) => rate.status === "active")
        .map((rate) => ({ value: rate.id, label: taxLabel(rate) })),
    ],
    [taxRates.rows, td.noTax],
  );
  const accountChoices = useMemo(
    () => [
      { value: "", label: td.accountDefault },
      ...accountOptions(accounts.rows, [kind === "ar" ? "revenue" : "expense"]),
    ],
    [accounts.rows, kind, td.accountDefault],
  );
  const missing = (ready: boolean, unavailable: boolean) =>
    ready || unavailable ? t.common.unknown : "…";

  function fillFromItem(index: number, item: Item | null) {
    if (!item) return;
    setValue(`lines.${index}.description`, item.name, { shouldValidate: true });
    const price = kind === "ar" ? item.salesPrice : item.purchasePrice;
    if (price && price.currency === getValues("currency")) {
      setValue(`lines.${index}.unitPrice`, price.amount, { shouldValidate: true });
    }
    setValue(`lines.${index}.taxRateId`, item.taxRateId ?? "");
    setValue(
      `lines.${index}.accountId`,
      (kind === "ar" ? item.salesAccountId : item.purchaseAccountId) ?? "",
    );
  }

  const current = lines ?? [];
  const hasDelivery = kind === "ar" && current.some((line) => isSourced(line));
  const hasReceipt = kind === "ap" && current.some((line) => line.receiptLineId);
  const showReceipt = kind === "ap" && (hasReceipt || receiptLines !== undefined);
  // The orders the billed receipts belong to: a column only when there are several.
  const orderCount = new Set(
    current.flatMap((line) => {
      const orderId = receiptLines?.get(line.receiptLineId)?.orderId;
      return orderId ? [orderId] : [];
    }),
  ).size;

  type Row = (typeof fields)[number];
  type Column = EditableColumn<Row>;

  const sourceColumns: Column[] = [
    ...(hasDelivery
      ? [
          {
            id: "delivery",
            header: t.sales.delivery,
            cell: ({ index }) => {
              const id = lines?.[index]?.deliveryLineId;
              if (!id) return dash;
              return (
                <span className={`${muted} font-mono text-xs`} title={td.sourcedLineHint}>
                  {deliveryLines?.get(id)?.number ?? "…"}
                </span>
              );
            },
          } satisfies Column,
        ]
      : []),
    ...(showReceipt && orderCount > 1
      ? [
          {
            id: "order",
            header: t.editor.orderColumn,
            cell: ({ index }) => {
              const id = lines?.[index]?.receiptLineId;
              const number = id ? receiptLines?.get(id)?.orderNumber : undefined;
              if (!id) return dash;
              return <span className={`${muted} font-mono text-xs`}>{number ?? "…"}</span>;
            },
          } satisfies Column,
        ]
      : []),
    ...(showReceipt
      ? [
          {
            id: "receipt",
            header: t.bill.receipt,
            cell: ({ index }) => {
              const id = lines?.[index]?.receiptLineId;
              if (!id) return dash;
              return (
                <span className={`${muted} font-mono text-xs`} title={tf.receiptLineHint}>
                  {receiptLines?.get(id)?.number ?? "…"}
                </span>
              );
            },
          } satisfies Column,
        ]
      : []),
  ];

  /** What was delivered or received, beside what is billed. */
  const sourcedQuantity: Column[] = [
    ...(hasDelivery && deliveryLines?.size
      ? [
          {
            id: "delivered",
            header: tf.delivered,
            align: "right",
            cell: ({ index }) => {
              const info = deliveryLines.get(lines?.[index]?.deliveryLineId ?? "");
              return info ? <span className={muted}>{formatQuantity(info.delivered)}</span> : dash;
            },
          } satisfies Column,
        ]
      : []),
    ...(showReceipt
      ? [
          {
            id: "received",
            header: t.editor.unbilled,
            align: "right",
            cell: ({ index }) => {
              const info = receiptLines?.get(lines?.[index]?.receiptLineId ?? "");
              return info ? (
                <span className={muted}>{formatQuantity(info.max ?? info.received)}</span>
              ) : (
                dash
              );
            },
          } satisfies Column,
        ]
      : []),
  ];

  const columns: Column[] = [
    {
      id: "item",
      header: td.item,
      frozen: true,
      cell: ({ index }) => {
        const line = lines?.[index];
        const delivered = kind === "ar" && isSourced(line ?? {});
        const received = kind === "ap" && Boolean(line?.receiptLineId);
        return (
          <Controller
            name={`lines.${index}.itemId`}
            control={control}
            render={({ field }) => (
              <ItemField
                value={field.value}
                onChange={field.onChange}
                onSelect={(item) => fillFromItem(index, item)}
                disabled={delivered || received}
                title={delivered ? td.sourcedLineHint : received ? tf.receiptLineHint : undefined}
              />
            )}
          />
        );
      },
    },
    {
      id: "description",
      header: td.lineDescription,
      className: "w-64 min-w-48",
      cell: ({ index }) => (
        <TextField
          seamless
          label={td.lineDescription}
          placeholder={td.lineDescription}
          error={errors.lines?.[index]?.description?.message}
          {...register(`lines.${index}.description`)}
        />
      ),
    },
    ...sourceColumns,
    ...sourcedQuantity,
    {
      id: "quantity",
      header: td.quantity,
      align: "right",
      className: "w-24 min-w-24",
      cell: ({ index }) => (
        <TextField
          seamless
          align="right"
          label={td.quantity}
          inputMode="decimal"
          error={errors.lines?.[index]?.quantity?.message}
          {...register(`lines.${index}.quantity`)}
        />
      ),
    },
    {
      id: "price",
      header: td.unitPrice,
      align: "right",
      className: "w-36 min-w-36",
      cell: ({ index }) => (
        <Controller
          name={`lines.${index}.unitPrice`}
          control={control}
          render={({ field, fieldState }) => (
            <MoneyField
              seamless
              label={td.unitPrice}
              currency={currency}
              decimals={2}
              error={fieldState.error?.message}
              name={field.name}
              ref={field.ref}
              value={field.value}
              onChange={field.onChange}
              onBlur={field.onBlur}
            />
          )}
        />
      ),
    },
    {
      id: "tax",
      header: td.tax,
      className: "w-40 min-w-36",
      cell: ({ index }) => {
        const chosen = lines?.[index]?.taxRateId ?? "";
        const saved = taxRates.byId.get(chosen);
        return (
          <Controller
            name={`lines.${index}.taxRateId`}
            control={control}
            render={({ field }) => (
              <SelectField
                seamless
                label={td.tax}
                value={field.value}
                onChange={field.onChange}
                options={withChosen(
                  taxOptions,
                  chosen,
                  saved ? taxLabel(saved) : missing(taxRates.ready, taxRates.unavailable),
                )}
              />
            )}
          />
        );
      },
    },
    {
      id: "account",
      header: t.kinds[kind].lineAccount,
      className: "w-56 min-w-48",
      cell: ({ index }) => {
        const chosen = lines?.[index]?.accountId ?? "";
        const saved = accounts.byId.get(chosen);
        return (
          <Controller
            name={`lines.${index}.accountId`}
            control={control}
            render={({ field }) => (
              <ComboboxField
                seamless
                label={t.kinds[kind].lineAccount}
                value={field.value}
                onChange={field.onChange}
                options={withChosen(
                  accountChoices,
                  chosen,
                  saved ? accountLabel(saved) : missing(accounts.ready, accounts.unavailable),
                )}
                emptyText={t.common.noResults}
              />
            )}
          />
        );
      },
    },
    ...(showReceipt
      ? [
          {
            id: "match",
            header: tf.match,
            cell: ({ index }) => {
              const line = lines?.[index];
              if (!line) return null;
              const match = lineMatch(line, receiptLines?.get(line.receiptLineId), tolerance);
              if (match.kind === "unknown") return dash;
              return (
                <span className="block px-3 whitespace-nowrap">
                  {match.kind === "matched" ? (
                    <Badge tone="success">{tf.chipMatched}</Badge>
                  ) : match.kind === "no_receipt" ? (
                    <Badge>{tf.chipNoReceipt}</Badge>
                  ) : match.kind === "within" ? (
                    <Badge tone="brand">{t.editor.chipWithin(match.percent)}</Badge>
                  ) : (
                    <Badge tone="warning">
                      {match.kind !== "price"
                        ? tf.chipOver
                        : match.percent
                          ? tf.chipPrice(match.percent)
                          : tf.chipPriceDiffers}
                    </Badge>
                  )}
                </span>
              );
            },
          } satisfies Column,
        ]
      : []),
    {
      id: "amount",
      header: td.amount,
      align: "right",
      cell: ({ index }) => {
        const line = lines?.[index];
        return (
          <span className="block px-3 font-semibold whitespace-nowrap text-zinc-900 dark:text-white">
            {formatMoney(fromUnits(line ? lineAmount(line) : 0n, 2), currency)}
          </span>
        );
      },
    },
  ];

  return (
    <EditableTable
      columns={columns}
      rows={fields}
      rowKey={(field) => field.id}
      onAddRow={() => append({ ...blankLine })}
      onRemoveRow={remove}
      minRows={allowEmpty ? 0 : 1}
      addLabel={td.addLine}
      minWidth={showReceipt || hasDelivery ? "88rem" : "68rem"}
      frozenWidth="15rem"
      error={errors.lines?.message ?? errors.lines?.root?.message}
      footer={
        <TableTotals
          rows={[
            { label: td.subtotal, value: formatMoney(totals.subtotal, currency) },
            { label: td.taxTotal, value: formatMoney(totals.tax, currency) },
            { label: td.total, value: formatMoney(totals.total, currency), strong: true },
          ]}
          note={td.estimateNote}
        />
      }
    />
  );
}
