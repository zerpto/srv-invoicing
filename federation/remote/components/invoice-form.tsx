import { ReceiptPercentIcon } from "@heroicons/react/24/outline";
import {
  Button,
  DateField,
  DocAside,
  DocAsideSection,
  DocFigure,
  LockedSourceList,
  SegmentedControl,
  TextField,
} from "@zerpto/ui";
import { useState } from "react";
import { Controller, FormProvider, useWatch } from "react-hook-form";
import type { AnyInvoice } from "../api/invoices";
import { isSourced, type SourcedArInvoice } from "../api/line-sources";
import { useBaseCurrency, useParty, useTaxRateLookup } from "../api/lookups";
import { useLinkedDelivery, useOrderDeliveries, useSalesOrders } from "../api/sales-chain";
import { useHost } from "../host";
import { previewTotals } from "../lib/decimal";
import { addDays, today, useFormatDay, useFormatMoney } from "../lib/format";
import { fromUnits, lineAmount } from "../lib/decimal";
import { emptyInvoice, type InvoiceValues } from "../lib/invoice-form-values";
import { salesChainAccess } from "../permissions";
import { sourceLink, type SourceLink } from "../router";
import { DeliveryInvoiceForm } from "./delivery-invoice-form";
import { FormFrame } from "./form-frame";
import { LinkError, LinkNotice } from "./link-notice";
import { LinesCard, NotesCard } from "./form-parts";
import type { DeliveryLineInfo } from "./line-items-editor";
import { RichPartyPicker } from "./rich-party-picker";
import { SalesFlow } from "./sales-flow";
import { SoonField } from "./soon";
import { PartyProfile } from "./party-profile";
import { useDocumentForm } from "./use-document-form";

/** Create a customer invoice (from deliveries or typed in), or edit a draft. */
export function InvoiceForm({ original }: { original?: AnyInvoice }) {
  if (original) return <DirectInvoiceForm original={original} />;
  return <NewInvoice />;
}

const skeleton = (
  <div aria-busy="true" className="h-96 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5" />
);

/**
 * `?order=so-` and `?delivery=dn-` make the invoice from what was delivered. Otherwise `?party=`
 * presets the customer (`?source=cus-` still works). Making an invoice from a delivery needs both
 * chain permissions.
 */
function NewInvoice() {
  const { t, permissions, search } = useHost();
  const chain = salesChainAccess(permissions);
  const canSource = chain.orders && chain.deliveries;
  const link = sourceLink("ar", search);
  const params = new URLSearchParams(search);
  const source = params.get("source") ?? "";
  const presetParty = source.startsWith("cus-") ? source : (params.get("party") ?? "");
  const [mode, setMode] = useState<"source" | "direct">(
    canSource && source.startsWith("cus-") ? "source" : "direct",
  );
  /** `null` until the user picks: then the link's customer counts. */
  const [picked, setPicked] = useState<string | null>(null);
  const party = picked ?? presetParty;
  const base = useBaseCurrency();

  if (link.order || link.delivery) {
    if (canSource) return <LinkedInvoice link={link} />;
    return (
      <LinkNotice
        kind="ar"
        link={link}
        title={t.links.cannotInvoice}
        body={t.links.noSalesAccess}
      />
    );
  }

  const toggle = canSource ? (
    <SegmentedControl
      label={t.editor.billSource}
      value={mode}
      onChange={setMode}
      options={[
        { value: "source" as const, label: t.editor.invoiceModes.deliveries },
        { value: "direct" as const, label: t.editor.invoiceModes.direct },
      ]}
    />
  ) : null;

  if (mode === "source") {
    return <DeliveryInvoiceForm customerId={party} onCustomerChange={setPicked} toggle={toggle} />;
  }
  // New documents default to the tenant's base currency: wait for it (or for it to fail).
  if (!base.settled) return skeleton;
  return (
    <DirectInvoiceForm
      initial={emptyInvoice(party, base.currency ?? "IDR", today())}
      onPartyChange={setPicked}
      toggle={toggle}
    />
  );
}

/** The invoice of a linked sales order, or of one delivery of it. */
function LinkedInvoice({ link }: { link: SourceLink }) {
  const { t } = useHost();
  // A link with no order finds it through the delivery.
  const delivery = useLinkedDelivery(link.delivery ?? "", !link.order);
  const orderId = link.order ?? delivery.data?.salesOrderId ?? "";
  const orders = useSalesOrders(orderId ? [orderId] : [], true);
  const notice = (body: string) => (
    <LinkNotice kind="ar" link={link} title={t.links.cannotInvoice} body={body} />
  );

  if (!link.order) {
    if (delivery.isError) {
      return <LinkError error={delivery.error} onRetry={() => delivery.refetch()} />;
    }
    if (delivery.isPending) return skeleton;
    if (!delivery.data) return notice(t.links.deliveryUnavailable);
  }
  if (orders.error) {
    if (orders.error.status === 404) return notice(t.links.orderNotFound);
    return <LinkError error={orders.error} onRetry={orders.refetch} />;
  }
  const order = orders.found.get(orderId);
  if (!order) return skeleton;
  if (order.status === "draft" || order.status === "cancelled") {
    return notice(t.links.orderNotInvoiceable);
  }
  return (
    <DeliveryInvoiceForm customerId={order.customerId} linked={{ order, link }} toggle={null} />
  );
}

function DirectInvoiceForm({
  original,
  initial: initialValues,
  onPartyChange,
  toggle,
}: {
  original?: AnyInvoice;
  initial?: InvoiceValues;
  onPartyChange?: (id: string) => void;
  toggle?: React.ReactNode;
}) {
  const { t, navigate, permissions } = useHost();
  const tk = t.kinds.ar;
  const td = t.documents;
  const tf = t.form;
  const { form, initial, formError, backHref, submit } = useDocumentForm({
    kind: "ar",
    original,
    initial: initialValues,
  });
  const {
    register,
    control,
    handleSubmit,
    formState: { errors, isSubmitting },
  } = form;
  const [partyId, invoiceDate, dueDate, currency, lines] = useWatch({
    control,
    name: ["partyId", "invoiceDate", "dueDate", "currency", "lines"],
  });
  const taxRates = useTaxRateLookup();
  const customer = useParty("ar", partyId || undefined);
  const formatDay = useFormatDay();
  const formatMoney = useFormatMoney();
  const totals = previewTotals(lines, (id) => taxRates.byId.get(id)?.rate);

  // An edit of lines made from deliveries shows what was delivered, where that can be read.
  const chain = salesChainAccess(permissions);
  const sourced = original ? (original as SourcedArInvoice).lines.filter(isSourced) : [];
  const deliveries = useOrderDeliveries(
    sourced.flatMap((line) => (line.salesOrderId ? [line.salesOrderId] : [])),
    chain.deliveries,
  );
  const deliveryLines = new Map<string, DeliveryLineInfo>(
    [...deliveries.found.values()].flatMap((delivery) =>
      delivery.lines.map(
        (line) => [line.id, { number: delivery.number, delivered: line.quantity }] as const,
      ),
    ),
  );

  const sourcedIds = [
    ...new Set(
      lines.flatMap((line) => (line.deliveryId && isSourced(line) ? [line.deliveryId] : [])),
    ),
  ];
  const takenBy = (deliveryId: string) =>
    lines
      .filter((line) => line.deliveryId === deliveryId)
      .reduce((sum, line) => sum + lineAmount(line), 0n);

  const terms = customer.data?.paymentTermsDays;
  const due = dueDate || (typeof terms === "number" ? addDays(invoiceDate, terms) : "");

  return (
    <FormProvider {...form}>
      <FormFrame
        onSubmit={handleSubmit((values) => submit(values))}
        error={formError}
        icon={ReceiptPercentIcon}
        kind={t.sales.kind}
        title={original ? original.number : tk.newTitle}
        flow={
          original ? (
            <SalesFlow invoice={original as SourcedArInvoice} sources={sourced} />
          ) : undefined
        }
        action={
          <Button type="submit" loading={isSubmitting}>
            {original ? t.editor.saveChanges : tf.createInvoice}
          </Button>
        }
        tools={
          <Button variant="ghost" onClick={() => navigate(backHref)} disabled={isSubmitting}>
            {t.common.cancel}
          </Button>
        }
        party={
          <div className="flex flex-col gap-3">
            {!original && (
              <>
                <Controller
                  name="partyId"
                  control={control}
                  render={({ field }) => (
                    <RichPartyPicker
                      kind="ar"
                      value={field.value}
                      onChange={(id) => {
                        field.onChange(id);
                        onPartyChange?.(id);
                      }}
                      error={errors.partyId?.message}
                      autoFocus
                    />
                  )}
                />
                {toggle}
              </>
            )}
            {partyId && <PartyProfile kind="ar" partyId={partyId} currency={currency} />}
            {sourcedIds.length > 0 && (
              <LockedSourceList
                label={t.editor.editSources.deliveries}
                hint={t.editor.editSources.hint}
                items={sourcedIds.map((id) => ({
                  id,
                  number: (
                    <span className="font-mono">
                      {[...deliveries.found.values()].find((d) => d.id === id)?.number ?? id}
                    </span>
                  ),
                  taken:
                    sourcedIds.length > 1
                      ? t.editor.editSources.takes(formatMoney(fromUnits(takenBy(id), 2), currency))
                      : undefined,
                }))}
              />
            )}
          </div>
        }
        figures={
          <>
            <DocFigure
              label={t.sales.invoiceTotal}
              value={formatMoney(totals.total, currency)}
              note={t.sales.lineCount(lines.length)}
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
          </>
        }
        main={
          <>
            <LinesCard kind="ar" deliveryLines={deliveryLines} />
            <NotesCard />
          </>
        }
        aside={
          <DocAside title={td.detailsTitle}>
            <DocAsideSection title={t.bill.dates}>
              <div className="flex flex-col gap-3">
                <Controller
                  name="invoiceDate"
                  control={control}
                  render={({ field }) => (
                    <DateField
                      label={td.invoiceDate}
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
                      hint={t.editor.dueHint}
                      value={field.value ?? ""}
                      onChange={field.onChange}
                      onBlur={field.onBlur}
                      error={errors.dueDate?.message}
                    />
                  )}
                />
              </div>
            </DocAsideSection>
            <DocAsideSection title={t.bill.accounting}>
              <div className="flex flex-col gap-3">
                <TextField
                  label={td.currency}
                  value={currency}
                  hint={t.editor.currencyFixed}
                  readOnly
                  disabled
                />
                <SoonField label={t.soon.taxInvoice} hint={t.soon.taxInvoiceHint} />
              </div>
            </DocAsideSection>
          </DocAside>
        }
      />
    </FormProvider>
  );
}
