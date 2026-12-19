import { CheckCircleIcon } from "@heroicons/react/20/solid";
import { ReceiptPercentIcon } from "@heroicons/react/24/outline";
import type { ApInvoice, GoodsReceipt, PurchaseOrder, PurchaseOrderLine } from "@zerpto/sdk";
import {
  Alert,
  Button,
  ConfirmDialog,
  DateField,
  DocAside,
  DocAsideSection,
  DocFigure,
  LockedSourceList,
  SegmentedControl,
  SourcePicker,
  SwitchField,
  TextField,
} from "@zerpto/ui";
import { useEffect, useState } from "react";
import { Controller, FormProvider, useWatch } from "react-hook-form";
import {
  useBillReceipts,
  useItems,
  usePurchaseOrders,
  useReceiptOrders,
  useVendorReceipts,
} from "../api/bill-chain";
import { type AnyInvoice, usePartyDocuments } from "../api/invoices";
import { useBaseCurrency, useParty, usePurchasingSettings, useTaxRateLookup } from "../api/lookups";
import { useErrorMessage } from "../api/use-error-message";
import { useHost } from "../host";
import { fromUnits, lineAmount, previewTotals, toApiDecimal, toUnits } from "../lib/decimal";
import { addDays, today, useFormatDay, useFormatMoney } from "../lib/format";
import {
  blankLine,
  emptyInvoice,
  type InvoiceValues,
  type LineValues,
} from "../lib/invoice-form-values";
import { billMatch, DEFAULT_PRICE_TOLERANCE, lineMatch, type ReceiptLineInfo } from "../lib/match";
import { billChainAccess } from "../permissions";
import { sourceLink } from "../router";
import { BillFlow } from "./bill-flow";
import { FormFrame } from "./form-frame";
import { LinesCard, NotesCard } from "./form-parts";
import { LinkError, LinkNotice } from "./link-notice";
import { PartyProfile } from "./party-profile";
import { RichPartyPicker } from "./rich-party-picker";
import { SoonBadge, SoonButton, SoonField } from "./soon";
import { idsOf } from "./source-stage";
import { useDocumentForm } from "./use-document-form";
import { useBillFileForm } from "./use-bill-shelf";

type Mode = "source" | "direct";

/** A line nothing has been typed into. */
const isBlank = (line: LineValues) =>
  !line.receiptLineId && !line.itemId && !line.description && !line.unitPrice;

const skeleton = (
  <div aria-busy="true" className="h-96 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5" />
);

/**
 * Create a vendor bill (from goods receipts or without one), or edit a draft. A new bill takes
 * `?receipt=` (a goods receipt, `gr-`), `?order=` (what is received and unbilled of a purchase
 * order, `po-`) and `?party=` (a vendor; `?source=vnd-` also works).
 */
export function BillForm({ original }: { original?: AnyInvoice }) {
  const { t, permissions, search } = useHost();
  const chain = billChainAccess(permissions);
  const base = useBaseCurrency();
  const params = new URLSearchParams(original ? "" : search);
  const source = params.get("source") ?? "";
  const link = sourceLink("ap", original ? "" : search);
  const receiptId = link.receipt ?? "";
  const orderId = receiptId ? "" : (link.order ?? "");
  const linkedReceipts = useBillReceipts(receiptId ? [receiptId] : [], chain.receipts);
  const linkedOrders = usePurchaseOrders(orderId ? [orderId] : [], chain.orders);

  if (original) return <Bill original={original} />;

  const notice = (body: string) => (
    <LinkNotice kind="ap" link={link} title={t.links.cannotBill} body={body} />
  );
  if (receiptId && !chain.receipts) return notice(t.links.noReceiptAccess);
  if (orderId && !(chain.receipts && chain.orders)) return notice(t.links.noOrderAccess);
  const failed = linkedReceipts.error ?? linkedOrders.error;
  if (failed) {
    if (failed.status === 404) {
      return notice(receiptId ? t.links.receiptUnavailable : t.links.orderNotFound);
    }
    return (
      <LinkError
        error={failed}
        onRetry={receiptId ? linkedReceipts.refetch : linkedOrders.refetch}
      />
    );
  }
  // The form starts once the tenant's currency and the linked record are known.
  if (!base.settled || linkedReceipts.pending || linkedOrders.pending) return skeleton;
  const receipt = linkedReceipts.found.get(receiptId);
  if (receipt && receipt.status !== "posted") return notice(t.links.receiptUnavailable);
  const order = linkedOrders.found.get(orderId);
  const party = source.startsWith("vnd-")
    ? source
    : (receipt?.vendorId ?? order?.vendorId ?? params.get("party") ?? "");
  const initial = emptyInvoice(party, base.currency ?? "IDR", today());
  return (
    <Bill
      initial={chain.receipts ? { ...initial, lines: [] } : initial}
      linkedReceiptId={receiptId}
      linkedOrder={order}
    />
  );
}

function Bill({
  original,
  initial: initialValues,
  linkedReceiptId = "",
  linkedOrder,
}: {
  original?: AnyInvoice;
  initial?: InvoiceValues;
  linkedReceiptId?: string;
  linkedOrder?: PurchaseOrder;
}) {
  const { t, navigate, permissions } = useHost();
  const tk = t.kinds.ap;
  const td = t.documents;
  const tf = t.form;
  const te = t.editor;
  const chain = billChainAccess(permissions);
  const formatDay = useFormatDay();
  const formatMoney = useFormatMoney();
  const errorMessage = useErrorMessage();
  const { form, initial, formError, backHref, submit } = useDocumentForm({
    kind: "ap",
    original,
    initial: initialValues,
  });
  const {
    register,
    control,
    handleSubmit,
    getValues,
    setValue,
    setError,
    formState: { errors, isSubmitting, isSubmitted },
  } = form;
  const [partyId, invoiceDate, dueDate, currency, lines] = useWatch({
    control,
    name: ["partyId", "invoiceDate", "dueDate", "currency", "lines"],
  });
  const [mode, setMode] = useState<Mode>(() =>
    chain.receipts && (!original || initial.lines.some((line) => line.receiptLineId))
      ? "source"
      : "direct",
  );
  /** The values waiting for "Post" to be confirmed. */
  const [posting, setPosting] = useState<InvoiceValues | null>(null);
  /** "Post" was pressed with no invoice file on the shelf. */
  const [fileAsked, setFileAsked] = useState(false);
  const taxRates = useTaxRateLookup();
  const vendor = useParty("ap", partyId || undefined);
  const settings = usePurchasingSettings(chain.orders);
  const tolerance = settings.data?.priceTolerancePercent ?? DEFAULT_PRICE_TOLERANCE;
  const shelf = useBillFileForm(original && "documentId" in original ? original.documentId : null);

  // The vendor's posted receipts, their order lines, and the vendor's other bills, which say which
  // receipt lines are already billed.
  const receipts = useVendorReceipts(partyId, chain.receipts);
  const receiptList = receipts.data ?? [];
  const documents = usePartyDocuments("ap", chain.receipts && partyId ? partyId : undefined);
  const orders = useReceiptOrders(receipts.data, chain.orders);
  const orderOfLine = new Map<string, { id: string; number: string }>();
  const orderLines = new Map<string, { line: PurchaseOrderLine; currency: string }>();
  for (const order of orders.found.values()) {
    for (const line of order.lines) {
      orderLines.set(line.id, { line, currency: order.currency });
      orderOfLine.set(line.id, { id: order.id, number: order.number });
    }
  }
  const items = useItems(
    receiptList.flatMap((receipt) => receipt.lines.map((line) => line.itemId)),
  );
  const held = new Set(
    (documents.data ?? [])
      .filter((bill) => bill.status !== "void" && bill.id !== original?.id)
      .flatMap((bill) => bill.lines)
      .flatMap((line) => (line.receiptLineId ? [line.receiptLineId] : [])),
  );
  const ready = Boolean(receipts.data && documents.data) && !orders.pending && !items.pending;

  const netUnits = (line: GoodsReceipt["lines"][number]) =>
    toUnits(line.quantity, 4) - toUnits(line.returnedQuantity ?? "0", 4);
  const openLines = (receipt: GoodsReceipt) =>
    receipt.lines.filter((line) => !held.has(line.id) && netUnits(line) > 0n);
  const onLines = new Set(lines.map((line) => line.receiptLineId).filter(Boolean));
  const selected = new Set(
    receiptList
      .filter((receipt) => receipt.lines.some((line) => onLines.has(line.id)))
      .map((receipt) => receipt.id),
  );
  const available = ready
    ? receiptList.filter((receipt) => selected.has(receipt.id) || openLines(receipt).length > 0)
    : [];
  /** What is left to bill of a receipt, at the order's prices. */
  const receiptValue = (receipt: GoodsReceipt) => {
    let total = 0n;
    for (const line of openLines(receipt)) {
      const price = orderLines.get(line.poLineId)?.line.unitPrice;
      if (price === undefined) return "";
      total += lineAmount({ quantity: fromUnits(netUnits(line), 4), unitPrice: price });
    }
    return formatMoney(fromUnits(total, 2), currency);
  };

  const receiptLines = new Map<string, ReceiptLineInfo>(
    receiptList.flatMap((receipt) =>
      receipt.lines.map(
        (line) =>
          [
            line.id,
            {
              number: receipt.number,
              received: line.quantity,
              max: toApiDecimal(fromUnits(netUnits(line), 4)),
              orderedPrice: orderLines.get(line.poLineId)?.line.unitPrice,
              orderId: orderOfLine.get(line.poLineId)?.id,
              orderNumber: orderOfLine.get(line.poLineId)?.number,
            },
          ] as const,
      ),
    ),
  );

  function setLines(next: LineValues[]) {
    setValue("lines", next, { shouldDirty: true, shouldValidate: isSubmitted });
  }

  /** Adds the lines of `receipts` still to bill, those `wanted` only. */
  function addReceipts(
    added: GoodsReceipt[],
    wanted: (line: GoodsReceipt["lines"][number]) => boolean = () => true,
  ) {
    const kept = getValues("lines").filter((line) => !isBlank(line));
    const next = added
      .flatMap((receipt) => openLines(receipt).filter(wanted))
      .filter((line) => !kept.some((existing) => existing.receiptLineId === line.id))
      .map((line): LineValues => {
        const ordered = orderLines.get(line.poLineId)?.line;
        return {
          ...blankLine,
          receiptLineId: line.id,
          itemId: line.itemId,
          description: ordered?.description || items.found.get(line.itemId)?.name || "",
          quantity: toApiDecimal(fromUnits(netUnits(line), 4)),
          unitPrice: ordered?.unitPrice ?? "",
          taxRateId: ordered?.taxRateId ?? "",
        };
      });
    // The first receipt of an otherwise empty bill sets its currency, from its order.
    const ordered = added
      .flatMap((receipt) => receipt.lines.filter(wanted))
      .map((line) => orderLines.get(line.poLineId))
      .find(Boolean);
    if (ordered && kept.length === 0) setValue("currency", ordered.currency);
    setLines([...kept, ...next]);
  }

  function toggleReceipt(receipt: GoodsReceipt, checked: boolean) {
    if (checked) {
      addReceipts([receipt]);
      return;
    }
    const ids = new Set(receipt.lines.map((line) => line.id));
    setLines(getValues("lines").filter((line) => !ids.has(line.receiptLineId)));
  }

  // `?receipt=gr-` or `?order=po-`: the lines still to bill of that receipt, or of that order on
  // any posted receipt, once everything they are made from has loaded.
  const [linkApplied, setLinkApplied] = useState(false);
  const linkedBill = !original && Boolean(linkedReceiptId || linkedOrder);
  const linkedOrderLineIds = new Set(linkedOrder?.lines.map((line) => line.id));
  const isLinkedLine = (line: GoodsReceipt["lines"][number]) =>
    !linkedOrder || linkedOrderLineIds.has(line.poLineId);
  const sourceReceipts = linkedOrder
    ? receiptList.filter((receipt) => receipt.lines.some(isLinkedLine))
    : receiptList.filter((receipt) => receipt.id === linkedReceiptId);
  const toApply = ready
    ? sourceReceipts.filter((receipt) => openLines(receipt).some(isLinkedLine))
    : [];
  useEffect(() => {
    if (!linkedBill || linkApplied || toApply.length === 0) return;
    setLinkApplied(true);
    addReceipts(toApply, isLinkedLine);
  });

  function changeMode(next: Mode) {
    setMode(next);
    const current = getValues("lines");
    if (next === "source") {
      setLines(current.filter((line) => !isBlank(line)));
      return;
    }
    const manual = current.filter((line) => !line.receiptLineId);
    setLines(manual.length > 0 ? manual : [{ ...blankLine }]);
  }

  const totals = previewTotals(lines, (id) => taxRates.byId.get(id)?.rate);
  const terms = vendor.data?.paymentTermsDays;
  const due = dueDate || (typeof terms === "number" ? addDays(invoiceDate, terms) : "");
  const match = billMatch(
    lines.map((line) => lineMatch(line, receiptLines.get(line.receiptLineId), tolerance)),
  );
  const showMatch = chain.receipts || lines.some((line) => line.receiptLineId);
  const needsApproval = match === "exceeds_tolerance";
  const emptyReceipts = !partyId
    ? te.pickVendor
    : receipts.isError
      ? errorMessage(receipts.error)
      : documents.isError
        ? errorMessage(documents.error)
        : !ready
          ? "…"
          : tf.noReceipts;
  /** What the schema can't say: the invoice number, quantities left to bill, accounts. */
  function check(values: InvoiceValues) {
    let fine = true;
    const fail = (name: Parameters<typeof setError>[0], message: string) => {
      setError(name, { type: "validate", message });
      fine = false;
    };
    if (!values.vendorInvoiceNumber.trim()) fail("vendorInvoiceNumber", te.vendorInvoiceRequired);
    values.lines.forEach((line, index) => {
      const info = receiptLines.get(line.receiptLineId);
      if (info && toUnits(line.quantity, 4) > toUnits(info.max ?? info.received, 4)) {
        fail(`lines.${index}.quantity`, te.overUnbilled);
      }
      if (!line.receiptLineId && !line.itemId && !line.accountId) {
        fail(`lines.${index}.accountId`, te.accountRequired);
      }
    });
    return fine;
  }

  const saveDraft = handleSubmit(async (values) => {
    if (!check(values)) return;
    await submit(values, false, await shelf.upload());
  });
  const askPost = handleSubmit((values) => {
    if (!check(values)) return;
    if (!shelf.hasFile) {
      setFileAsked(true);
      return;
    }
    setFileAsked(false);
    setPosting(values);
  });

  // The flow bar of an edit shows the saved bill's receipts; of a new bill from a link, those on
  // its lines, plus the linked receipt until its lines are in.
  const flow = original ? (
    <BillFlow
      bill={original as ApInvoice}
      receiptIds={(original as { receiptIds?: string[] }).receiptIds ?? []}
    />
  ) : linkedBill ? (
    <BillFlow receiptIds={idsOf([linkApplied ? undefined : linkedReceiptId, ...selected])} />
  ) : undefined;

  const receiptItems = original
    ? [
        ...new Set(
          original.lines.flatMap((line) => (line.receiptLineId ? [line.receiptLineId] : [])),
        ),
      ]
    : [];
  const billedReceipts = original
    ? receiptList.filter((receipt) => receipt.lines.some((line) => receiptItems.includes(line.id)))
    : [];
  const takenBy = (receipt: GoodsReceipt) => {
    const ids = new Set(receipt.lines.map((line) => line.id));
    return lines
      .filter((line) => ids.has(line.receiptLineId))
      .reduce((sum, line) => sum + lineAmount(line), 0n);
  };

  // A link that leaves nothing to bill says why.
  if (linkedBill && !linkApplied) {
    const failed = receipts.error ?? documents.error;
    if (failed) {
      const retry = () => {
        void receipts.refetch();
        void documents.refetch();
      };
      return <LinkError error={failed} onRetry={retry} />;
    }
    if (ready && toApply.length === 0) {
      const body = !linkedOrder
        ? t.links.receiptBilled
        : sourceReceipts.length > 0
          ? t.links.allBilled
          : t.links.nothingReceived;
      const link = linkedOrder ? { order: linkedOrder.id } : { receipt: linkedReceiptId };
      return <LinkNotice kind="ap" link={link} title={t.links.nothingToBill} body={body} />;
    }
  }

  return (
    <FormProvider {...form}>
      <FormFrame
        onSubmit={(event) => {
          event.preventDefault();
          void saveDraft(event);
        }}
        error={formError}
        icon={ReceiptPercentIcon}
        kind={t.bill.kind}
        title={original ? original.number : tk.newTitle}
        overlay={shelf.preview}
        flow={flow}
        action={
          original ? (
            <Button type="submit" loading={isSubmitting}>
              {te.saveChanges}
            </Button>
          ) : needsApproval ? (
            <SoonButton variant="primary" hint={t.soon.submitApprovalHint}>
              {t.soon.submitApproval}
            </SoonButton>
          ) : (
            <Button onClick={() => void askPost()} disabled={isSubmitting}>
              <CheckCircleIcon aria-hidden="true" className="size-4" />
              {td.post}
            </Button>
          )
        }
        tools={
          original ? (
            <Button variant="ghost" onClick={() => navigate(backHref)} disabled={isSubmitting}>
              {t.common.cancel}
            </Button>
          ) : (
            <>
              <Button type="submit" variant="secondary" loading={isSubmitting}>
                {td.saveDraft}
              </Button>
              <Button variant="ghost" onClick={() => navigate(backHref)} disabled={isSubmitting}>
                {t.common.cancel}
              </Button>
            </>
          )
        }
        party={
          <div className="flex flex-col gap-3">
            {!original && !linkedBill && (
              <>
                <Controller
                  name="partyId"
                  control={control}
                  render={({ field }) => (
                    <RichPartyPicker
                      kind="ap"
                      value={field.value}
                      onChange={(id) => {
                        field.onChange(id);
                        // Another vendor's receipts can't be on this bill.
                        const kept = getValues("lines").filter((line) => !line.receiptLineId);
                        setLines(
                          mode === "direct" && kept.length === 0 ? [{ ...blankLine }] : kept,
                        );
                      }}
                      error={errors.partyId?.message}
                      autoFocus
                    />
                  )}
                />
                {chain.receipts && (
                  <SegmentedControl<Mode>
                    label={te.billSource}
                    value={mode}
                    onChange={changeMode}
                    options={[
                      { value: "source", label: te.billModes.receipts },
                      { value: "direct", label: te.billModes.direct },
                    ]}
                  />
                )}
              </>
            )}
            {partyId && <PartyProfile kind="ap" partyId={partyId} currency={currency} />}
            {original
              ? receiptItems.length > 0 && (
                  <LockedSourceList
                    label={te.editSources.receipts}
                    hint={te.editSources.hint}
                    items={(billedReceipts.length > 0
                      ? billedReceipts.map((receipt) => ({
                          id: receipt.id,
                          number: <span className="font-mono">{receipt.number}</span>,
                          meta: formatDay(receipt.receivedDate),
                          taken: te.editSources.takes(
                            formatMoney(fromUnits(takenBy(receipt), 2), currency),
                          ),
                        }))
                      : ((original as { receiptIds?: string[] }).receiptIds?.map((id) => ({
                          id,
                          number: <span className="font-mono text-xs">{id}</span>,
                        })) ?? [])
                    ).map((item, _, all) =>
                      all.length > 1 ? item : { ...item, taken: undefined },
                    )}
                  />
                )
              : mode === "source" &&
                chain.receipts && (
                  <SourcePicker
                    label={te.receiptsLabel}
                    empty={emptyReceipts}
                    lockedHint={linkedBill ? te.receiptLocked : undefined}
                    selectLabel={te.selectReceipt}
                    options={available.map((receipt) => ({
                      id: receipt.id,
                      number: <span className="font-mono">{receipt.number}</span>,
                      meta: tf.receiptMeta(
                        formatDay(receipt.receivedDate),
                        openLines(receipt).length,
                      ),
                      value: receiptValue(receipt),
                      checked: selected.has(receipt.id),
                      locked: linkedBill && receipt.id === linkedReceiptId,
                    }))}
                    onToggle={(id, checked) => {
                      const receipt = receiptList.find((candidate) => candidate.id === id);
                      if (receipt) toggleReceipt(receipt, checked);
                    }}
                  />
                )}
          </div>
        }
        figures={
          <>
            <DocFigure
              label={t.bill.billTotal}
              value={formatMoney(totals.total, currency)}
              note={t.bill.totalNote(
                formatMoney(totals.subtotal, currency),
                formatMoney(totals.tax, currency),
              )}
            />
            <DocFigure
              label={td.dueDateLabel}
              value={due ? formatDay(new Date(`${due}T00:00:00`)) : "—"}
              note={
                dueDate
                  ? undefined
                  : typeof terms === "number"
                    ? tf.dueFromTerms(terms)
                    : tf.termsApply
              }
            />
            {showMatch && (
              <DocFigure
                label={t.match.label}
                value={match === "unknown" ? "—" : t.match[match]}
                tone={needsApproval ? "danger" : undefined}
                note={
                  match === "unknown"
                    ? tf.matchUnknown
                    : needsApproval
                      ? te.approvalNote(tolerance)
                      : te.noApproval
                }
                size="md"
              />
            )}
          </>
        }
        main={
          <>
            {fileAsked && !shelf.hasFile && <Alert>{te.fileNeeded}</Alert>}
            <LinesCard
              kind="ap"
              receiptLines={chain.receipts ? receiptLines : undefined}
              allowEmpty={mode === "source"}
              tolerance={tolerance}
            />
            <NotesCard />
            {shelf.card}
            <p className="flex items-center gap-2 text-xs text-zinc-500 dark:text-zinc-400">
              <SoonBadge />
              <span title={t.soon.taxInvoiceFileHint}>{t.soon.taxInvoiceFile}</span>
            </p>
          </>
        }
        aside={
          <DocAside title={td.detailsTitle}>
            <DocAsideSection title={t.bill.vendorInvoice}>
              <div className="flex flex-col gap-3">
                <TextField
                  label={td.vendorInvoiceNumber}
                  hint={td.vendorInvoiceNumberHint}
                  error={errors.vendorInvoiceNumber?.message}
                  {...register("vendorInvoiceNumber")}
                />
                <SoonField label={t.soon.taxInvoice} hint={t.soon.taxInvoiceHint} />
              </div>
            </DocAsideSection>
            <DocAsideSection title={t.bill.dates}>
              <div className="flex flex-col gap-3">
                <Controller
                  name="invoiceDate"
                  control={control}
                  render={({ field }) => (
                    <DateField
                      label={t.bill.billDate}
                      value={field.value ?? ""}
                      onChange={field.onChange}
                      onBlur={field.onBlur}
                      error={errors.invoiceDate?.message}
                    />
                  )}
                />
                <Controller
                  name="dueDate"
                  control={control}
                  render={({ field }) => (
                    <DateField
                      label={td.dueDateLabel}
                      hint={te.dueHint}
                      value={field.value ?? ""}
                      onChange={field.onChange}
                      onBlur={field.onBlur}
                      error={errors.dueDate?.message}
                    />
                  )}
                />
                <Controller
                  name="applyDownPayments"
                  control={control}
                  render={({ field }) => (
                    <SwitchField
                      label={td.applyDownPayments}
                      description={td.applyDownPaymentsHint}
                      checked={field.value}
                      onChange={field.onChange}
                    />
                  )}
                />
              </div>
            </DocAsideSection>
            <DocAsideSection title={t.bill.accounting}>
              <TextField
                label={td.currency}
                value={currency}
                hint={te.currencyFixed}
                readOnly
                disabled
              />
            </DocAsideSection>
          </DocAside>
        }
      />
      <ConfirmDialog
        open={posting !== null}
        onClose={() => setPosting(null)}
        title={original ? td.postTitle(original.number) : tf.postNew}
        description={td.postBody}
        confirmLabel={td.postSubmit}
        onConfirm={async () => {
          if (posting) await submit(posting, true, await shelf.upload());
          return true;
        }}
      />
    </FormProvider>
  );
}
