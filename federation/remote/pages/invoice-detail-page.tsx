import { useQueryClient } from "@tanstack/react-query";
import { PageContainer, QueryError, Section } from "@zerpto/ui";
import { type DocKind, invoicesPath, isBill, useInvoice } from "../api/invoices";
import type { SourcedArInvoice } from "../api/line-sources";
import { invalidateResource } from "../api/query";
import { BillView } from "../components/bill-view";
import { InvoiceView } from "../components/invoice-view";
import { useHost } from "../host";
import { invoiceAccess } from "../permissions";

/** One customer invoice or vendor bill, as a read-only document page with its workflow actions. */
export function InvoiceDetailPage({ kind, id }: { kind: DocKind; id: string }) {
  const { permissions } = useHost();
  const { read } = invoiceAccess(permissions, kind);
  const queryClient = useQueryClient();
  const invoice = useInvoice(kind, read ? id : undefined);

  if (!read) return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  if (invoice.isPending) {
    return (
      <div
        aria-busy="true"
        className="h-[32rem] animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5"
      />
    );
  }
  if (invoice.isError) {
    return (
      <PageContainer>
        <Section>
          <QueryError error={invoice.error} onRetry={() => invoice.refetch()} />
        </Section>
      </PageContainer>
    );
  }

  const refresh = () => invalidateResource(queryClient, invoicesPath(kind));
  const data = invoice.data;
  if (isBill(data)) return <BillView id={id} bill={data} refresh={refresh} />;
  // A customer invoice read on its own carries its lines' sources.
  return <InvoiceView id={id} invoice={data as SourcedArInvoice} refresh={refresh} />;
}
