import { EyeIcon, PencilSquareIcon } from "@heroicons/react/20/solid";
import { DocumentTextIcon, PlusIcon } from "@heroicons/react/24/outline";
import {
  Badge,
  type Column,
  Alert,
  DataTable,
  EmptyState,
  PageContainer,
  PageHeader,
  QueryError,
  RowMenu,
  Section,
  SegmentedControl,
  type SortItem,
  TableList,
  TextLink,
} from "@zerpto/ui";
import type { ApInvoice } from "@zerpto/sdk";
import { useState } from "react";
import { useBillReceipts, usePurchaseOrders } from "../api/bill-chain";
import {
  type AnyInvoice,
  type DocKind,
  type InvoiceSort,
  isBill,
  LIST_TABS,
  type ListTab,
  partyIdOf,
  useInvoiceList,
  useOpenInvoices,
  useTabCounts,
} from "../api/invoices";
import type { SourcedArInvoice } from "../api/line-sources";
import { usePartyOptions } from "../api/lookups";
import { useOrderDeliveries, useSalesOrders } from "../api/sales-chain";
import { PartyField, PartyName } from "../components/party-field";
import { StatusBadge } from "../components/status-badge";
import { useHost } from "../host";
import { fromUnits, toUnits } from "../lib/decimal";
import { isOverdue, useFormatDay, useFormatMoney } from "../lib/format";
import { useUrlParam, useUrlText } from "../lib/use-url-param";
import { billChainAccess, invoiceAccess, salesChainAccess } from "../permissions";
import { paths, sourceLink, withoutSourceLink } from "../router";

/**
 * `/invoicing/invoices` (AR) and `/invoicing/bills` (AP): the document list, with the filter tabs
 * (all, draft, open, overdue, paid), a search over the rows loaded, a filter by customer or vendor
 * and sorting by number, date or due date. Tab, party and sort live in the URL. A "see all" link
 * from another page (`?order=`, `?delivery=`, `?receipt=`) narrows the list to that record, with a
 * line that says so.
 */
export function InvoicesPage({ kind }: { kind: DocKind }) {
  const { permissions } = useHost();
  if (!invoiceAccess(permissions, kind).read) {
    return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  }
  // Keyed: AR and AP keep no state between each other.
  return <InvoiceList key={kind} kind={kind} />;
}

/** Column id to the API's sort field. */
const SORT_FIELDS = { number: "number", date: "invoice_date", due: "due_date" } as const;
type SortColumn = keyof typeof SORT_FIELDS;
const SORTS: InvoiceSort[] = [
  "number",
  "-number",
  "invoice_date",
  "-invoice_date",
  "due_date",
  "-due_date",
];

const unique = (ids: (string | null | undefined)[]) => [
  ...new Set(ids.filter((id): id is string => Boolean(id))),
];

/** Records by their number; "…" for one not read yet. */
function Refs({ ids, found }: { ids: string[]; found: Map<string, { number: string }> }) {
  if (ids.length === 0) return "—";
  return (
    <span className="flex gap-2 font-mono">
      {ids.map((id) => {
        const record = found.get(id);
        // Another service's document: its page is not linked yet (see todo.md).
        return <span key={id}>{record ? record.number : "…"}</span>;
      })}
    </span>
  );
}

const sourcesOf = (invoice: AnyInvoice, key: "salesOrderId" | "deliveryId") =>
  isBill(invoice) ? [] : unique((invoice as SourcedArInvoice).lines.map((line) => line[key]));

function InvoiceList({ kind }: { kind: DocKind }) {
  const { t, permissions, navigate, search } = useHost();
  const tk = t.kinds[kind];
  const tl = t.lists;
  const td = t.documents;
  const { manage } = invoiceAccess(permissions, kind);
  const formatDay = useFormatDay();
  const formatMoney = useFormatMoney();
  const [tab, setTab] = useUrlParam<ListTab>("status", "all", LIST_TABS);
  const [party, setParty] = useUrlText("party");
  const [sortParam, setSortParam] = useUrlText("sort");
  const [query, setQuery] = useState("");
  const apiSort = SORTS.find((value) => value === sortParam);

  const link = sourceLink(kind, search);
  const linked = Boolean(link.order || link.delivery || link.receipt);
  const filters = { ...(party && { partyId: party }), ...(linked && { link }) };
  const paged = tab === "all" || tab === "draft" || tab === "paid";
  const pagedList = useInvoiceList(
    kind,
    {
      ...filters,
      ...(tab === "draft" && { status: "draft" as const }),
      ...(tab === "paid" && { status: "paid" as const }),
      ...(apiSort && { sort: apiSort }),
    },
    paged,
  );
  const everyList = useOpenInvoices(
    kind,
    { ...filters, ...(apiSort && { sort: apiSort }) },
    tab === "overdue",
    !paged,
  );
  const counts = useTabCounts(kind, filters);
  const parties = usePartyOptions(kind);
  const partyNames = new Map((parties.data?.rows ?? []).map((row) => [row.id, row.name]));

  // The API has no search: it looks through the rows that are loaded.
  const wanted = query.trim().toLocaleLowerCase();
  const matches = (row: AnyInvoice) =>
    !wanted ||
    [
      row.number,
      isBill(row) ? row.vendorInvoiceNumber : undefined,
      partyNames.get(partyIdOf(row)),
      row.notes,
      ...row.lines.map((line) => line.description),
    ].some((text) => text?.toLocaleLowerCase().includes(wanted));

  const list: TableList<AnyInvoice> = paged
    ? { ...pagedList, rows: pagedList.rows.filter(matches) }
    : {
        rows: (everyList.data ?? []).filter(matches),
        isPending: everyList.isPending,
        isError: everyList.isError,
        error: everyList.error,
        refetch: everyList.refetch,
        hasNextPage: false,
        isFetchingNextPage: false,
        fetchNextPage: () => {},
      };

  // The API sorts by one field.
  const sortColumn = (Object.keys(SORT_FIELDS) as SortColumn[]).find(
    (column) => SORT_FIELDS[column] === apiSort?.replace(/^-/, ""),
  );
  const sort: SortItem[] = sortColumn
    ? [{ id: sortColumn, direction: apiSort?.startsWith("-") ? "desc" : "asc" }]
    : [];
  function changeSort(next: SortItem[]) {
    const item = next.at(-1);
    const field = item && SORT_FIELDS[item.id as SortColumn];
    setSortParam(field ? `${item.direction === "desc" ? "-" : ""}${field}` : "");
  }

  const salesChain = salesChainAccess(permissions);
  const orderIds = unique(list.rows.flatMap((row) => sourcesOf(row, "salesOrderId")));
  const orders = useSalesOrders(orderIds, kind === "ar" && salesChain.orders);
  const deliveries = useOrderDeliveries(orderIds, kind === "ar" && salesChain.deliveries);
  const receipts = useBillReceipts(
    unique(list.rows.flatMap((row) => (isBill(row) ? (row.receiptIds ?? []) : []))),
    kind === "ap" && billChainAccess(permissions).receipts,
  );

  // What the link names, by its number where the user may read it.
  const chain = billChainAccess(permissions);
  const linkedSalesOrder = useSalesOrders(
    kind === "ar" && link.order ? [link.order] : [],
    salesChain.orders,
  );
  const linkedPurchaseOrder = usePurchaseOrders(
    kind === "ap" && link.order ? [link.order] : [],
    chain.orders,
  );
  const linkedReceipt = useBillReceipts(link.receipt ? [link.receipt] : [], chain.receipts);
  const tls = t.links;
  const linkedName = link.delivery
    ? tls.named(tls.sources.delivery, deliveries.found.get(link.delivery)?.number)
    : link.receipt
      ? tls.named(tls.sources.receipt, linkedReceipt.found.get(link.receipt)?.number)
      : link.order
        ? kind === "ar"
          ? tls.named(tls.sources.salesOrder, linkedSalesOrder.found.get(link.order)?.number)
          : tls.named(tls.sources.purchaseOrder, linkedPurchaseOrder.found.get(link.order)?.number)
        : "";

  const money = (value: string, row: AnyInvoice) => formatMoney(value, row.currency);
  const owed = (row: AnyInvoice) => row.status !== "draft" && row.status !== "void";
  const paid = (row: AnyInvoice) =>
    owed(row) ? money(fromUnits(toUnits(row.total, 2) - toUnits(row.amountDue, 2), 2), row) : "—";
  const dueDate = (row: AnyInvoice) => (
    <span className={isOverdue(row) ? "text-danger-700 dark:text-danger-400" : undefined}>
      {formatDay(row.dueDate)}
    </span>
  );

  const number: Column<AnyInvoice> = {
    id: "number",
    header: tk.number,
    frozen: true,
    sortable: true,
    cell: (row) => (
      <>
        <TextLink href={paths.detail(kind, row.id)} className="font-mono font-medium">
          {row.number}
        </TextLink>
        <span className="mt-1 flex flex-col items-start gap-1 text-zinc-500 lg:hidden dark:text-zinc-400">
          <span>
            <PartyName kind={kind} id={partyIdOf(row)} />
          </span>
          {dueDate(row)}
          <StatusBadge status={row.status} />
        </span>
      </>
    ),
  };
  const partyColumn: Column<AnyInvoice> = {
    id: "party",
    header: tk.party,
    hideBelow: "lg",
    cell: (row) => (
      <span className="block max-w-56 truncate">
        <PartyName kind={kind} id={partyIdOf(row)} />
      </span>
    ),
  };
  const date: Column<AnyInvoice> = {
    id: "date",
    header: kind === "ap" ? t.bill.billDate : td.invoiceDate,
    hideBelow: kind === "ar" ? "lg" : "xl",
    sortable: true,
    cell: (row) => formatDay(row.invoiceDate),
  };
  const due: Column<AnyInvoice> = {
    id: "due",
    header: td.dueDate,
    hideBelow: "lg",
    sortable: true,
    cell: dueDate,
  };
  const statusColumn: Column<AnyInvoice> = {
    id: "status",
    header: td.status,
    hideBelow: "lg",
    cell: (row) => <StatusBadge status={row.status} />,
  };
  const total: Column<AnyInvoice> = {
    id: "total",
    header: td.total,
    align: "right",
    hideBelow: "md",
    cell: (row) => (
      <span className="font-medium text-zinc-900 dark:text-white">{money(row.total, row)}</span>
    ),
  };
  const paidColumn: Column<AnyInvoice> = {
    id: "paid",
    header: t.bill.paid,
    align: "right",
    hideBelow: "xl",
    cell: paid,
  };
  const open: Column<AnyInvoice> = {
    id: "amount-due",
    header: td.amountDue,
    align: "right",
    cell: (row) => (
      <span className="font-medium text-zinc-900 dark:text-white">
        {owed(row) ? money(row.amountDue, row) : "—"}
      </span>
    ),
  };
  const menu: Column<AnyInvoice> = {
    id: "menu",
    header: t.common.actions,
    srOnly: true,
    narrow: true,
    cell: (row) => (
      <RowMenu
        label={t.common.actions}
        items={[
          {
            label: t.common.view,
            icon: EyeIcon,
            onClick: () => navigate(paths.detail(kind, row.id)),
          },
          {
            label: t.common.edit,
            icon: PencilSquareIcon,
            onClick: () => navigate(paths.edit(kind, row.id)),
            hidden: !manage || row.status !== "draft",
          },
        ]}
      />
    ),
  };

  const columns: Column<AnyInvoice>[] =
    kind === "ar"
      ? [
          number,
          partyColumn,
          date,
          due,
          ...(orders.found.size > 0
            ? [
                {
                  id: "order",
                  header: t.sales.order,
                  hideBelow: "xl",
                  cell: (row) => <Refs ids={sourcesOf(row, "salesOrderId")} found={orders.found} />,
                } satisfies Column<AnyInvoice>,
              ]
            : []),
          ...(deliveries.found.size > 0
            ? [
                {
                  id: "delivery",
                  header: t.sales.delivery,
                  hideBelow: "xl",
                  cell: (row) => (
                    <Refs ids={sourcesOf(row, "deliveryId")} found={deliveries.found} />
                  ),
                } satisfies Column<AnyInvoice>,
              ]
            : []),
          total,
          paidColumn,
          open,
          statusColumn,
          menu,
        ]
      : [
          number,
          {
            id: "vendor-invoice",
            header: t.bill.vendorInvoice,
            hideBelow: "xl",
            cell: (row) => (
              <span className="font-mono">{(row as ApInvoice).vendorInvoiceNumber || "—"}</span>
            ),
          },
          partyColumn,
          date,
          due,
          ...(receipts.found.size > 0
            ? [
                {
                  id: "receipts",
                  header: t.list.receipts,
                  hideBelow: "xl",
                  cell: (row) => (
                    <Refs ids={(row as ApInvoice).receiptIds ?? []} found={receipts.found} />
                  ),
                } satisfies Column<AnyInvoice>,
              ]
            : []),
          total,
          paidColumn,
          open,
          {
            id: "match",
            header: t.match.label,
            hideBelow: "xl",
            cell: (row) => {
              const match = (row as ApInvoice).matchStatus;
              if (!match || match === "not_applicable") return "—";
              return (
                <Badge tone={match === "exceeds_tolerance" ? "warning" : "success"} dot>
                  {t.match[match]}
                </Badge>
              );
            },
          },
          statusColumn,
          menu,
        ];

  const createButton = manage ? (
    <TextLink href={linked ? paths.newFrom(kind, link) : paths.new(kind, party)} variant="primary">
      <PlusIcon aria-hidden="true" className="size-5" />
      {tk.create}
    </TextLink>
  ) : undefined;

  return (
    <PageContainer>
      <PageHeader title={tk.title} actions={createButton} />
      {linked && (
        <Alert tone="info">
          <span className="flex flex-wrap items-center gap-x-3 gap-y-1">
            {tls.filtered[kind](linkedName)}
            <TextLink href={`${paths.list(kind)}${withoutSourceLink(search)}`}>
              {tls.showAll}
            </TextLink>
          </span>
        </Alert>
      )}
      <Section>
        <DataTable
          list={list}
          columns={columns}
          rowKey={(row) => row.id}
          filtered={tab !== "all" || Boolean(party) || Boolean(wanted)}
          isSearchable
          searchValue={query}
          onSearchChange={setQuery}
          searchPlaceholder={tl.search}
          sort={sort}
          onSortChange={changeSort}
          filters={
            <>
              <SegmentedControl
                label={tl.tabsLabel}
                size="sm"
                value={tab}
                onChange={setTab}
                options={LIST_TABS.map((value) => {
                  const label = tl.tabs[value];
                  const count = counts[value];
                  return { value, label: count === null ? label : `${label} · ${count}` };
                })}
              />
              <div className="w-full sm:w-64">
                <PartyField
                  kind={kind}
                  value={party}
                  onChange={setParty}
                  label={tk.party}
                  anyLabel={tk.anyParty}
                  compact
                />
              </div>
            </>
          }
          empty={
            <EmptyState
              icon={DocumentTextIcon}
              title={linked ? tls.none[kind](linkedName) : tk.empty}
              description={linked ? undefined : tk.emptyBody}
              action={createButton}
            />
          }
        />
      </Section>
    </PageContainer>
  );
}
