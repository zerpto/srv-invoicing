import { ListBulletIcon, ReceiptPercentIcon } from "@heroicons/react/24/outline";
import {
  Button,
  DataTable,
  DocAside,
  DocAsideSection,
  DocCard,
  DocFigure,
  DocFooter,
  EmptyState,
  Initials,
  LockedSourceList,
  RichPicker,
  type RichOption,
  TextAreaField,
  TextField,
} from "@zerpto/ui";
import { useQueryClient } from "@tanstack/react-query";
import { parseDate, type SalesOrder } from "@zerpto/sdk";
import { type FormEvent, useState } from "react";
import { toast } from "sonner";
import {
  AR_INVOICES,
  createInvoiceFromOrder,
  updateArInvoice,
  usePartyDocuments,
} from "../api/invoices";
import type { SourcedArInvoice } from "../api/line-sources";
import { useBaseCurrency, useParty } from "../api/lookups";
import { invalidateResource } from "../api/query";
import { useCustomerOrders, useOrderDeliveries } from "../api/sales-chain";
import { useErrorMessage } from "../api/use-error-message";
import { useHost } from "../host";
import { fromUnits, lineAmount, toUnits } from "../lib/decimal";
import { addDays, today, useFormatDay, useFormatMoney, useFormatQuantity } from "../lib/format";
import { newIdempotencyKey, shouldRotateIdempotencyKey } from "../lib/forms";
import { staticList, TABLE_BODY } from "../lib/table";
import { paths, type SourceLink } from "../router";
import { FormFrame } from "./form-frame";
import { LinkError, LinkNotice } from "./link-notice";
import { PartyProfile } from "./party-profile";
import { RichPartyPicker } from "./rich-party-picker";
import { SalesFlow } from "./sales-flow";
import { SoonField } from "./soon";

type PreviewLine = {
  id: string;
  delivery: string;
  description: string;
  quantity: string;
  unitPrice: string;
};

/**
 * A new invoice from posted deliveries: one the user picks of the customer's, or, opened by a link,
 * all that is left to invoice of the linked order (or of the linked delivery). The API copies the
 * lines from the sales order, so they are shown but not edited here; the draft is edited after it
 * is created.
 */
export function DeliveryInvoiceForm({
  customerId,
  onCustomerChange,
  linked,
  toggle,
}: {
  customerId: string;
  onCustomerChange?: (id: string) => void;
  linked?: { order: SalesOrder; link: SourceLink };
  toggle: React.ReactNode;
}) {
  const { t, navigate } = useHost();
  const tf = t.form;
  const td = t.documents;
  const te = t.editor;
  const formatDay = useFormatDay();
  const formatMoney = useFormatMoney();
  const formatQuantity = useFormatQuantity();
  const errorMessage = useErrorMessage();
  const queryClient = useQueryClient();

  const linkedDeliveryId = linked?.link.delivery;
  const [chosen, setChosen] = useState("");
  const [invoiceDate, setInvoiceDate] = useState(today);
  const [dueDate, setDueDate] = useState("");
  const [notes, setNotes] = useState("");
  const [key, setKey] = useState(newIdempotencyKey);
  const [errors, setErrors] = useState<{ delivery?: string; date?: string }>({});
  const [formError, setFormError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  const orders = useCustomerOrders(customerId, !linked);
  const invoiceable = linked
    ? [linked.order]
    : (orders.data ?? []).filter(
        (order) => order.status !== "draft" && order.status !== "cancelled",
      );
  const deliveries = useOrderDeliveries(
    invoiceable.map((order) => order.id),
    true,
  );
  const documents = usePartyDocuments("ar", customerId || undefined);
  const customer = useParty("ar", customerId || undefined);
  const base = useBaseCurrency();

  /** Delivery lines already on an invoice that isn't void. */
  const held = new Set(
    (documents.data ?? [])
      .filter((invoice) => invoice.status !== "void")
      .flatMap((invoice) => (invoice as SourcedArInvoice).lines)
      .flatMap((line) => (line.deliveryLineId ? [line.deliveryLineId] : [])),
  );
  // Nothing is offered until what is already invoiced is known.
  const open = documents.data
    ? [...deliveries.found.values()]
        .filter((delivery) => delivery.status === "posted")
        .flatMap((delivery) => {
          const order = invoiceable.find((candidate) => candidate.id === delivery.salesOrderId);
          const lines = delivery.lines.filter((line) => !held.has(line.id));
          return order && lines.length > 0 ? [{ delivery, order, lines }] : [];
        })
        .sort((a, b) => b.delivery.deliveryDate.getTime() - a.delivery.deliveryDate.getTime())
    : [];
  /** What the invoice is made from: all of one order, so one customer and currency. */
  const selected = linked
    ? open.filter(({ delivery }) => !linkedDeliveryId || delivery.id === linkedDeliveryId)
    : open.filter(({ delivery }) => delivery.id === chosen);
  const order = selected[0]?.order;
  const currency = order?.currency;

  const valueOf = ({ order: source, lines }: (typeof open)[number]) =>
    lines.reduce((sum, line) => {
      const ordered = source.lines.find((candidate) => candidate.id === line.soLineId);
      return sum + lineAmount({ quantity: line.quantity, unitPrice: ordered?.unitPrice ?? "0" });
    }, 0n);

  const preview: PreviewLine[] = selected.flatMap(({ delivery, order: source, lines }) =>
    lines.map((line) => {
      const ordered = source.lines.find((candidate) => candidate.id === line.soLineId);
      return {
        id: line.id,
        delivery: delivery.number,
        description: ordered?.description ?? "…",
        quantity: line.quantity,
        unitPrice: ordered?.unitPrice ?? "0",
      };
    }),
  );
  const total = preview.reduce((sum, line) => sum + lineAmount(line), 0n);
  const money = (units: bigint) => (currency ? formatMoney(fromUnits(units, 2), currency) : "—");

  const outstanding = documents.data
    ?.filter(
      (invoice) =>
        invoice.currency === currency &&
        (invoice.status === "posted" || invoice.status === "partially_paid"),
    )
    .reduce((sum, invoice) => sum + toUnits(invoice.amountDue, 2), 0n);

  const terms = customer.data?.paymentTermsDays;
  const due = dueDate || (typeof terms === "number" ? addDays(invoiceDate, terms) : "");

  const options: RichOption[] = open.map((entry) => ({
    value: entry.delivery.id,
    title: entry.delivery.number,
    code: entry.order.number,
    subtitle: formatDay(entry.delivery.deliveryDate),
    media: <Initials name={entry.delivery.number} />,
    details: [te.deliveryOrder(entry.order.number), te.deliveryOption(entry.lines.length)],
    stats: [
      { label: te.statLines, value: String(entry.lines.length) },
      {
        label: te.statValue,
        value: formatMoney(fromUnits(valueOf(entry), 2), entry.order.currency),
      },
    ],
  }));

  async function onSubmit(event: FormEvent) {
    event.preventDefault();
    const next = {
      delivery: order ? undefined : tf.deliveryRequired,
      date: invoiceDate ? undefined : t.validation.dateRequired,
    };
    setErrors(next);
    setFormError(null);
    if (!order || !invoiceDate) return;
    setSaving(true);
    const result = await createInvoiceFromOrder(
      order.id,
      {
        invoiceDate: parseDate(invoiceDate),
        dueDate: dueDate ? parseDate(dueDate) : undefined,
        deliveryIds: selected.map(({ delivery }) => delivery.id),
      },
      key,
    );
    if (!result.ok) {
      setSaving(false);
      if (shouldRotateIdempotencyKey(result)) setKey(newIdempotencyKey());
      setFormError(errorMessage(result));
      return;
    }
    // The from-order call takes no notes: they go on the new draft.
    if (notes.trim()) {
      const patched = await updateArInvoice(result.data.id, { notes: notes.trim() });
      if (!patched.ok) toast.error(errorMessage(patched));
    }
    await invalidateResource(queryClient, AR_INVOICES);
    toast.success(td.draftCreated(result.data.number));
    navigate(paths.detail("ar", result.data.id));
  }

  const emptyDeliveries = !customerId
    ? tf.chooseCustomerFirst
    : deliveries.pending || documents.isPending || orders.isPending
      ? "…"
      : te.noOpenDeliveries;

  // A link that leaves nothing to invoice says why. Not while saving: the new draft then holds the
  // lines, and the page is about to open it.
  if (linked && !saving) {
    const failed = deliveries.error ?? documents.error;
    if (failed) {
      const retry = () => {
        deliveries.refetch();
        void documents.refetch();
      };
      return <LinkError error={failed} onRetry={retry} />;
    }
    if (!deliveries.loaded || !documents.data) {
      return (
        <div
          aria-busy="true"
          className="h-96 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5"
        />
      );
    }
    if (selected.length === 0) {
      const wanted = linkedDeliveryId ? deliveries.found.get(linkedDeliveryId) : undefined;
      const posted = [...deliveries.found.values()].some((d) => d.status === "posted");
      const body = linkedDeliveryId
        ? !wanted
          ? t.links.deliveryNotOfOrder
          : wanted.status !== "posted"
            ? t.links.deliveryUnavailable
            : t.links.deliveryInvoiced
        : posted
          ? t.links.allInvoiced
          : t.links.nothingDelivered;
      return (
        <LinkNotice kind="ar" link={linked.link} title={t.links.nothingToInvoice} body={body} />
      );
    }
  }

  return (
    <FormFrame
      onSubmit={onSubmit}
      error={
        formError ??
        (documents.isError ? errorMessage(documents.error) : undefined) ??
        (orders.isError ? errorMessage(orders.error) : undefined)
      }
      icon={ReceiptPercentIcon}
      kind={t.sales.kind}
      title={t.kinds.ar.newTitle}
      flow={
        selected.length > 0 ? (
          <SalesFlow
            sources={selected.map(({ delivery }) => ({
              salesOrderId: delivery.salesOrderId,
              deliveryId: delivery.id,
            }))}
          />
        ) : undefined
      }
      action={
        <Button type="submit" loading={saving}>
          {tf.createInvoice}
        </Button>
      }
      tools={
        <Button variant="ghost" onClick={() => navigate(paths.list("ar"))} disabled={saving}>
          {t.common.cancel}
        </Button>
      }
      party={
        <div className="flex flex-col gap-3">
          {!linked && (
            <>
              <RichPartyPicker
                kind="ar"
                value={customerId}
                onChange={(id) => {
                  onCustomerChange?.(id);
                  setChosen("");
                }}
                autoFocus={!customerId}
              />
              {toggle}
            </>
          )}
          {customerId && (
            <PartyProfile
              kind="ar"
              partyId={customerId}
              currency={currency ?? base.currency ?? "IDR"}
            />
          )}
          {linked ? (
            <LockedSourceList
              label={te.editSources.deliveries}
              hint={linkedDeliveryId ? te.deliveryLocked : t.links.orderDeliveries}
              items={selected.map((entry) => ({
                id: entry.delivery.id,
                number: <span className="font-mono">{entry.delivery.number}</span>,
                meta: formatDay(entry.delivery.deliveryDate),
                taken:
                  selected.length > 1 ? te.editSources.takes(money(valueOf(entry))) : undefined,
              }))}
            />
          ) : (
            <div className="max-w-xl">
              <RichPicker
                size="md"
                label={te.invoiceDeliveryLabel}
                value={chosen}
                onChange={(id) => {
                  setChosen(id);
                  setErrors({});
                }}
                options={options}
                placeholder={te.invoiceDeliveryPlaceholder}
                emptyText={emptyDeliveries}
                disabled={!customerId}
                error={errors.delivery}
              />
            </div>
          )}
        </div>
      }
      figures={
        <>
          <DocFigure
            label={t.sales.invoiceTotal}
            value={money(total)}
            note={t.sales.lineCount(preview.length)}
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
          {outstanding !== undefined && currency && (
            <DocFigure
              label={tf.owedAfter}
              value={money(outstanding + total)}
              note={tf.owedAfterNote}
            />
          )}
        </>
      }
      main={
        <>
          {preview.length > 0 && (
            <DocCard
              title={t.sales.items}
              subtitle={t.sales.lineCount(preview.length)}
              bodyClassName={TABLE_BODY}
            >
              <DataTable
                list={staticList(preview)}
                rowKey={(line) => line.id}
                empty={<EmptyState icon={ListBulletIcon} title={t.bill.noLines} />}
                columns={[
                  {
                    id: "item",
                    header: td.item,
                    frozen: true,
                    cell: (line) => (
                      <span className="block max-w-[22rem] truncate" title={line.description}>
                        {line.description}
                      </span>
                    ),
                  },
                  {
                    id: "delivery",
                    header: t.sales.delivery,
                    hideBelow: "md",
                    cell: (line) => <span className="font-mono text-xs">{line.delivery}</span>,
                  },
                  {
                    id: "qty",
                    header: td.quantity,
                    align: "right",
                    cell: (line) => formatQuantity(line.quantity),
                  },
                  {
                    id: "price",
                    header: td.unitPrice,
                    align: "right",
                    hideBelow: "md",
                    cell: (line) => (currency ? formatMoney(line.unitPrice, currency) : "—"),
                  },
                  {
                    id: "amount",
                    header: td.amount,
                    align: "right",
                    cell: (line) => money(lineAmount(line)),
                  },
                ]}
              />
              <DocFooter
                notesTitle={td.notes}
                notes={[tf.sourceNote]}
                totals={[{ label: td.total, value: money(total), emphasis: "grand" }]}
              />
            </DocCard>
          )}
          <DocCard title={td.notes}>
            <TextAreaField
              label={td.notes}
              placeholder={td.notesPlaceholder}
              value={notes}
              onChange={(event) => setNotes(event.target.value)}
            />
          </DocCard>
        </>
      }
      aside={
        <DocAside title={td.detailsTitle}>
          <DocAsideSection title={t.bill.dates}>
            <div className="flex flex-col gap-3">
              <TextField
                label={td.invoiceDate}
                type="date"
                value={invoiceDate}
                onChange={(event) => setInvoiceDate(event.target.value)}
                error={errors.date}
              />
              <TextField
                label={td.dueDateLabel}
                type="date"
                hint={te.dueHint}
                value={dueDate}
                onChange={(event) => setDueDate(event.target.value)}
              />
            </div>
          </DocAsideSection>
          <DocAsideSection title={t.bill.accounting}>
            <div className="flex flex-col gap-3">
              <TextField label={td.currency} value={currency ?? ""} readOnly disabled />
              <SoonField label={t.soon.taxInvoice} hint={t.soon.taxInvoiceHint} />
            </div>
          </DocAsideSection>
        </DocAside>
      }
    />
  );
}
