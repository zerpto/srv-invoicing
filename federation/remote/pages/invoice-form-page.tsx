import { Alert, PageContainer, QueryError, Section, TextLink } from "@zerpto/ui";
import { type DocKind, useInvoice } from "../api/invoices";
import { BillForm } from "../components/bill-form";
import { InvoiceForm } from "../components/invoice-form";
import { useHost } from "../host";
import { invoiceAccess } from "../permissions";
import { paths } from "../router";

const skeleton = (
  <div aria-busy="true" className="h-96 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5" />
);

/** Create (no id) or edit (a draft's id) a customer invoice or a vendor bill on its own page. */
export function InvoiceFormPage({ kind, invoiceId }: { kind: DocKind; invoiceId?: string }) {
  const { t, permissions } = useHost();
  const { manage } = invoiceAccess(permissions, kind);
  const existing = useInvoice(kind, manage ? invoiceId : undefined);

  if (!manage) return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  if (invoiceId) {
    if (existing.isPending) return skeleton;
    if (existing.isError) {
      return (
        <PageContainer>
          <Section>
            <QueryError error={existing.error} onRetry={() => existing.refetch()} />
          </Section>
        </PageContainer>
      );
    }
    if (existing.data.status !== "draft") {
      return (
        <PageContainer>
          <div className="space-y-6">
            <Alert tone="info">{t.documents.onlyDrafts}</Alert>
            <TextLink href={paths.detail(kind, invoiceId)} variant="secondary">
              {t.documents.openDocument(existing.data.number)}
            </TextLink>
          </div>
        </PageContainer>
      );
    }
    return kind === "ar" ? (
      <InvoiceForm original={existing.data} />
    ) : (
      <BillForm original={existing.data} />
    );
  }
  return kind === "ar" ? <InvoiceForm /> : <BillForm />;
}
