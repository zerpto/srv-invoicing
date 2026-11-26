import { DocumentTextIcon } from "@heroicons/react/24/outline";
import { EmptyState, PageContainer, QueryError, Section, TextLink } from "@zerpto/ui";
import type { DocKind } from "../api/invoices";
import type { ActionError } from "../api/result";
import { useHost } from "../host";
import { paths, type SourceLink } from "../router";

/**
 * Instead of the new page, when the link it was opened by can't be followed: nothing left to bill
 * or invoice, no access, or a record that isn't there. It offers the documents the link already
 * has, and a new one without it.
 */
export function LinkNotice({
  kind,
  link,
  title,
  body,
}: {
  kind: DocKind;
  link: SourceLink;
  title: string;
  body: string;
}) {
  const { t } = useHost();
  return (
    <PageContainer>
      <Section>
        <EmptyState
          icon={DocumentTextIcon}
          title={title}
          description={body}
          action={
            <div className="flex flex-wrap justify-center gap-2">
              <TextLink href={paths.list(kind, link)} variant="primary">
                {t.links.see[kind]}
              </TextLink>
              <TextLink href={paths.new(kind)} variant="secondary">
                {t.kinds[kind].create}
              </TextLink>
            </div>
          }
        />
      </Section>
    </PageContainer>
  );
}

/** A read the new page can't start without has failed. */
export function LinkError({ error, onRetry }: { error: ActionError; onRetry: () => void }) {
  return (
    <PageContainer>
      <Section>
        <QueryError error={error} onRetry={onRetry} />
      </Section>
    </PageContainer>
  );
}
